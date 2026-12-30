//! Drawing to a non-page context.
//!
//! In 90% of the cases, you will not have to use streams. In most cases,
//! all you need to do when using this crate is to first construct a document,
//! and then add new pages to the document and use the [`Page::surface`] method to get
//! access to the drawing context. However, there are cases when you don't want to
//! draw on the main page surface, but instead you want to create a "sub-surface"
//! where you can draw independently of the main page contents. This is what streams
//! are there for. Currently, there are only two situations where you need to do that:
//!
//! - When using masks and defining the contents of the mask.
//! - When using a pattern fill or stroke and defining the contents of the pattern.
//!
//! If you want to do any of the two above, you need to call the [`Surface::stream_builder`] method
//! of the current surface. The stream builder represents a kind of sub-context that is
//! independent of the main surface you are working with. Once you have a stream builder, you
//! can once again invoke the [`StreamBuilder::surface`] method, and use this new surface to define the contents
//! of your mask/pattern. In the end, you can call [`StreamBuilder::finish`] which will return a [`Stream`] object.
//! This [`Stream`] object contains the encoded instructions of the mask/pattern, which you can
//! then use to create new [`Pattern`]/[`Mask`] objects.
//!
//! [`Page::surface`]: crate::page::Page::surface
//! [`Surface::stream_builder`]: crate::surface::Surface::stream_builder
//! [`Pattern`]: crate::graphics::paint::Pattern
//! [`Mask`]: crate::graphics::mask::Mask

use std::borrow::Cow;
use std::cell::RefCell;
use std::ops::DerefMut;

use flate2::{Compress, Compression, FlushCompress, Status};
use miniz_oxide::deflate::compress_to_vec_zlib;
use pdf_writer::{Array, Dict, Name};

use crate::chunk_container::ChunkContainer;
use crate::configure::ValidationError;
use crate::content::ContentBuilder;
use crate::geom::{Rect, Transform};
use crate::resource::{ResourceDictionary, ResourceDictionaryBuilder};
use crate::serialize::SerializeContext;
use crate::surface::Surface;
use crate::SerializeSettings;

/// A stream.
///
/// See the module description for an explanation of its purpose.
// The only reason we implement clone for this type is that in some cases,
// we might need to clone a pattern (including its stream)
#[derive(Debug, Hash, Eq, PartialEq, Clone)]
pub struct Stream {
    pub(crate) content: Vec<u8>,
    pub(crate) bbox: Rect,
    // Important: Each object that uses a stream must ensure to pass on the validation
    // errors to the `SerializeContext` at some point. Currently, only `Mask`,
    // `TilingPattern`, `InternalPage` and `XObject` require that.
    pub(crate) validation_errors: Vec<ValidationError>,
    pub(crate) resource_dictionary: ResourceDictionary,
    pub(crate) uses_mask: bool,
    /// The `StructParents` key of a stream with marked content of its own.
    pub(crate) struct_parent: Option<i32>,
}

impl Stream {
    pub(crate) fn new(
        content: Vec<u8>,
        bbox: Rect,
        validation_errors: Vec<ValidationError>,
        resource_dictionary: ResourceDictionary,
        uses_mask: bool,
    ) -> Self {
        Self {
            content,
            bbox,
            validation_errors,
            resource_dictionary,
            uses_mask,
            struct_parent: None,
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.content.is_empty()
    }

    pub(crate) fn empty() -> Self {
        Self {
            content: vec![],
            bbox: Rect::from_xywh(0.0, 0.0, 0.0, 0.0).unwrap(),
            validation_errors: vec![],
            resource_dictionary: ResourceDictionaryBuilder::new().finish(),
            uses_mask: false,
            struct_parent: None,
        }
    }
}

/// A builder to create streams.
pub struct StreamBuilder<'a> {
    sc: &'a mut SerializeContext,
    chunk_container: &'a mut ChunkContainer,
    stream: Stream,
}

impl<'a> StreamBuilder<'a> {
    pub(crate) fn new(
        sc: &'a mut SerializeContext,
        chunk_container: &'a mut ChunkContainer,
    ) -> Self {
        Self {
            sc,
            chunk_container,
            stream: Stream::empty(),
        }
    }

    /// Get the surface of the stream builder.
    pub fn surface(&mut self) -> Surface<'_> {
        // Stream builders cannot have any tags since we always pass a dummy
        // identifier. Only main page content streams can have one.
        let finish_fn = Box::new(|stream, _| {
            self.stream = stream;
        });

        Surface::new(
            self.sc,
            self.chunk_container,
            ContentBuilder::new(Transform::identity(), true, self.sc),
            None,
            finish_fn,
        )
    }

    /// Turn the stream builder into a stream.
    pub fn finish(self) -> Stream {
        self.stream
    }
}

/// A PDF stream filter.
#[derive(Debug, Copy, Clone)]
pub(crate) enum StreamFilter {
    Flate,
    FlateMemoized,
    AsciiHex,
    #[cfg(feature = "raster-images")]
    Dct,
}

impl StreamFilter {
    pub(crate) fn to_name(self) -> Name<'static> {
        match self {
            Self::AsciiHex => Name(b"ASCIIHexDecode"),
            Self::Flate => Name(b"FlateDecode"),
            Self::FlateMemoized => Name(b"FlateDecode"),
            #[cfg(feature = "raster-images")]
            Self::Dct => Name(b"DCTDecode"),
        }
    }

    pub(crate) fn is_binary(&self) -> bool {
        match self {
            StreamFilter::Flate => true,
            StreamFilter::FlateMemoized => true,
            StreamFilter::AsciiHex => false,
            #[cfg(feature = "raster-images")]
            StreamFilter::Dct => true,
        }
    }
}

impl StreamFilter {
    #[track_caller]
    pub(crate) fn apply(&self, content: &[u8]) -> Vec<u8> {
        match self {
            StreamFilter::Flate => deflate_encode(content),
            StreamFilter::FlateMemoized => deflate_encode_memoized(content),
            StreamFilter::AsciiHex => hex_encode(content),
            // Note: We don't actually encode manually with DCT, because
            // this is only used for JPEG images which are already encoded,
            // so this shouldn't be called at all.
            #[cfg(feature = "raster-images")]
            StreamFilter::Dct => panic!("can't apply dct decode"),
        }
    }
}

/// Allows us to keep track of the filters that a stream has and
/// apply them in an orderly fashion.
#[derive(Debug, Clone)]
pub(crate) enum StreamFilters {
    None,
    Single(StreamFilter),
    Multiple(Vec<StreamFilter>),
}

impl StreamFilters {
    pub(crate) fn add(&mut self, stream_filter: StreamFilter) {
        match self {
            StreamFilters::None => *self = StreamFilters::Single(stream_filter),
            StreamFilters::Single(cur) => {
                *self = StreamFilters::Multiple(vec![*cur, stream_filter])
            }
            StreamFilters::Multiple(cur) => cur.push(stream_filter),
        }
    }

    pub(crate) fn is_binary(&self) -> bool {
        match self {
            StreamFilters::None => false,
            StreamFilters::Single(s) => s.is_binary(),
            StreamFilters::Multiple(m) => m.last().unwrap().is_binary(),
        }
    }
}

pub(crate) struct FilterStreamBuilder<'a> {
    content: Cow<'a, [u8]>,
    filters: StreamFilters,
    is_binary: bool,
}

impl<'a> FilterStreamBuilder<'a> {
    fn empty(content: &'a [u8]) -> Self {
        Self {
            content: Cow::Borrowed(content),
            filters: StreamFilters::None,
            is_binary: false,
        }
    }

    fn binary(content: &'a [u8]) -> Self {
        Self {
            is_binary: true,
            ..Self::empty(content)
        }
    }

    pub(crate) fn new_from_content_stream(
        content: &'a [u8],
        serialize_settings: &SerializeSettings,
    ) -> Self {
        let mut filter_stream = Self::empty(content);

        if serialize_settings.compress_content_streams {
            filter_stream.add_filter(StreamFilter::FlateMemoized);
        }

        filter_stream
    }

    pub(crate) fn new_from_deflated(content: &'a [u8]) -> Self {
        let mut filter_stream = Self::empty(content);
        filter_stream.add_unapplied_filter(StreamFilter::Flate);

        filter_stream
    }

    pub(crate) fn new_from_binary_data(content: &'a [u8]) -> Self {
        let mut filter_stream = Self::binary(content);
        filter_stream.add_filter(StreamFilter::Flate);

        filter_stream
    }

    pub(crate) fn new_auto_compressed(content: &'a [u8]) -> Self {
        let filter_stream = Self::new_from_binary_data(content);

        const MAX_COMPRESSED_SIZE: usize = 75;
        if content.is_empty()
            || 100 * filter_stream.content.len() / content.len() > MAX_COMPRESSED_SIZE
        {
            return Self::binary(content);
        }

        filter_stream
    }

    pub(crate) fn new_from_uncompressed(content: &'a [u8]) -> Self {
        Self::binary(content)
    }

    #[cfg(feature = "raster-images")]
    pub(crate) fn new_from_jpeg_data(content: &'a [u8]) -> Self {
        let mut filter_stream = Self::empty(content);
        // JPEG data already is DCT encoded.
        filter_stream.add_unapplied_filter(StreamFilter::Dct);

        filter_stream
    }

    pub(crate) fn finish(mut self, serialize_settings: &SerializeSettings) -> FilterStream<'a> {
        if serialize_settings.ascii_compatible
            && !self.content.is_empty()
            && (self.filters.is_binary()
                || (self.is_binary && self.content.iter().any(|byte| !byte.is_ascii())))
        {
            self.add_filter(StreamFilter::AsciiHex);
        }

        FilterStream {
            content: self.content,
            filters: self.filters,
        }
    }

    fn add_filter(&mut self, filter: StreamFilter) {
        self.content = Cow::Owned(filter.apply(&self.content));
        self.filters.add(filter);
    }

    fn add_unapplied_filter(&mut self, filter: StreamFilter) {
        self.filters.add(filter);
    }
}

pub(crate) struct FilterStream<'a> {
    content: Cow<'a, [u8]>,
    filters: StreamFilters,
}

impl FilterStream<'_> {
    pub(crate) fn encoded_data(&self) -> &[u8] {
        &self.content
    }

    pub(crate) fn filter_count(&self) -> usize {
        match &self.filters {
            StreamFilters::None => 0,
            StreamFilters::Single(_) => 1,
            StreamFilters::Multiple(filters) => filters.len(),
        }
    }

    pub(crate) fn write_filters<'b, T>(&self, mut dict: T)
    where
        T: DerefMut<Target = Dict<'b>>,
    {
        match &self.filters {
            StreamFilters::None => {}
            StreamFilters::Single(filter) => {
                dict.deref_mut().pair(Name(b"Filter"), filter.to_name());
            }
            StreamFilters::Multiple(filters) => {
                dict.deref_mut()
                    .insert(Name(b"Filter"))
                    .start::<Array>()
                    .items(filters.iter().map(|f| f.to_name()).rev());
            }
        }
    }
}

#[cfg_attr(feature = "comemo", comemo::memoize)]
fn deflate_encode_memoized(data: &[u8]) -> Vec<u8> {
    deflate_encode(data)
}

/// What zlib-rs makes of the streams of a PDF at this level is within a few
/// percent of what miniz_oxide makes of them at level 6, in half the time.
const COMPRESSION_LEVEL: u32 = 5;

thread_local! {
    /// Kept from one stream to the next: a document can have a small stream for
    /// each of its glyphs, and a compressor is a few hundred KB to allocate.
    static COMPRESSOR: RefCell<Compress> =
        RefCell::new(Compress::new(Compression::new(COMPRESSION_LEVEL), true));
}

pub(crate) fn deflate_encode(data: &[u8]) -> Vec<u8> {
    COMPRESSOR.with_borrow_mut(|compressor| {
        compressor.reset();
        // The bytes can depend on the space the compressor is given, so its size
        // is one of the data alone.
        let mut output = Vec::with_capacity(data.len() / 2 + 64);
        loop {
            let rest = &data[compressor.total_in() as usize..];
            // zlib-rs reads no more than this in a call, and would end the stream there.
            let flush = if rest.len() > u32::MAX as usize {
                FlushCompress::None
            } else {
                FlushCompress::Finish
            };
            let status = compressor.compress_vec(rest, &mut output, flush).unwrap();
            if status == Status::StreamEnd {
                // Images are kept until the document is finished, and can deflate
                // to a thousandth of their size.
                output.shrink_to_fit();
                return output;
            }
            output.reserve(output.capacity().max(64));
        }
    })
}

/// Deflate the samples of an image.
///
/// zlib-rs finds no repetition of three bytes, which is a pixel in color, but at its
/// level 9, whose time has no useful bound. An image of a few colors in no order, a
/// dithered one for example, is then much larger than with miniz_oxide. That one is
/// several times slower, so it is only used where parts of the image show that it makes
/// a difference.
pub(crate) fn deflate_samples(data: &[u8]) -> Vec<u8> {
    const PARTS: usize = 8;
    const PART: usize = 1 << 13;
    const MINIZ_LEVEL: u8 = 6;

    let encoded = deflate_encode(data);
    if encoded.len() <= data.len() / 8 {
        return encoded;
    }

    let deflate_with_miniz = |data: &[u8]| {
        let mut encoded = compress_to_vec_zlib(data, MINIZ_LEVEL);
        encoded.shrink_to_fit();
        encoded
    };
    let is_worth = |miniz: &[u8], zlib: &[u8]| miniz.len() <= zlib.len() / 8 * 7;

    if data.len() <= PARTS * PART {
        let other = deflate_with_miniz(data);
        return if is_worth(&other, &encoded) {
            other
        } else {
            encoded
        };
    }
    let step = (data.len() - PART) / (PARTS - 1);
    let parts: Vec<u8> = (0..PARTS)
        .flat_map(|i| &data[i * step..][..PART])
        .copied()
        .collect();
    if !is_worth(&deflate_with_miniz(&parts), &deflate_encode(&parts)) {
        return encoded;
    }
    drop(encoded);
    deflate_with_miniz(data)
}

fn hex_encode(data: &[u8]) -> Vec<u8> {
    use std::fmt::Write;

    const COLUMNS: usize = 35;
    let len = data.len();
    let capacity = 2 * len + len / COLUMNS;
    let mut output = String::with_capacity(capacity);
    for (index, byte) in data.iter().enumerate() {
        write!(output, "{byte:02X}").unwrap();
        if index % COLUMNS == COLUMNS - 1 {
            output.push('\n');
        }
    }
    output.into_bytes()
}

#[cfg(test)]
mod deflate_tests {
    use std::io::Read;

    use super::{deflate_encode, deflate_samples};

    fn noise(len: usize) -> Vec<u8> {
        let mut state = 1u32;
        std::iter::repeat_with(|| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state as u8
        })
        .take(len)
        .collect()
    }

    #[test]
    fn pixels_of_a_few_colors_in_no_order_are_deflated_as_pixels() {
        let pixels: Vec<u8> = noise(400_000)
            .iter()
            .flat_map(|i| [*i, i.wrapping_mul(7), i.wrapping_mul(29)])
            .collect();
        assert!(deflate_encode(&pixels).len() > pixels.len() * 3 / 4);
        assert!(deflate_samples(&pixels).len() < pixels.len() * 11 / 20);
        // Also where most of the image is of one color, its middle too.
        let mut figure = vec![255; pixels.len() * 3];
        figure[..pixels.len()].copy_from_slice(&pixels);
        assert!(deflate_samples(&figure).len() < pixels.len() * 11 / 20);
        // Also in an image smaller than the parts.
        let icon = &pixels[..60_000];
        assert!(deflate_samples(icon).len() < deflate_encode(icon).len() / 8 * 7);
        // Those that miniz_oxide gains nothing on stay as they are.
        let noise = noise(400_000);
        assert_eq!(deflate_samples(&noise), deflate_encode(&noise));
        assert_eq!(deflate_samples(b""), deflate_encode(b""));
    }

    #[test]
    fn a_stream_is_deflated_the_same_whatever_came_before() {
        let text = b"0 0 m 10 20 30 40 50 60 c f\n".repeat(5000);
        // Bytes nothing shortens: more is written than was read.
        let noise = noise(200_000);
        assert!(deflate_encode(&noise).len() > noise.len());
        let flat = deflate_encode(&vec![255; 1 << 20]);
        assert!(flat.capacity() < 4096);
        let contents = [&b""[..], b"q", &text, &noise];
        let fresh = contents.map(|content| {
            let content = content.to_vec();
            std::thread::spawn(move || deflate_encode(&content))
                .join()
                .unwrap()
        });
        for (content, fresh) in contents
            .iter()
            .zip(&fresh)
            .chain(contents.iter().zip(&fresh).rev())
        {
            let encoded = deflate_encode(content);
            assert_eq!(&encoded, fresh);
            let mut decoded = Vec::new();
            flate2::read::ZlibDecoder::new(&encoded[..])
                .read_to_end(&mut decoded)
                .unwrap();
            assert_eq!(&decoded, content);
        }
    }
}
