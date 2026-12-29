//! Lattices of grays.

use std::hash::{Hash, Hasher};
use std::ops::DerefMut;
use std::sync::Arc;

use pdf_writer::types::Predictor;
use pdf_writer::writers::DecodeParms;
use pdf_writer::{Finish, Name, Ref};

use crate::chunk_container::ChunkContainer;
use crate::geom::Rect;
use crate::graphics::color::luma;
use crate::resource;
use crate::resource::Resourceable;
use crate::serialize::{Cacheable, SerializeContext};
use crate::stream::FilterStreamBuilder;
use crate::util::set_colorspace;

/// The largest coordinate of 16 bits.
const LARGEST: f32 = 65535.0;

/// The bytes of a vertex: two coordinates of 16 bits and a gray of 8.
const VERTEX: usize = 5;

/// Why a [`Lattice`] is not made.
const NOT_A_LATTICE: &str = "a lattice needs two finite and rising columns and rows at least, and a gray for each of their crossings";

#[derive(Debug, PartialEq)]
struct Repr {
    columns: Vec<f32>,
    rows: Vec<f32>,
    grays: Vec<u8>,
    bounds: Rect,
}

impl Eq for Repr {}

impl Hash for Repr {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for side in [&self.columns, &self.rows] {
            side.len().hash(state);
            side.iter().for_each(|at| at.to_bits().hash(state));
        }
        self.grays.hash(state);
    }
}

/// A gray at each crossing of columns and rows, interpolated between them: a
/// lattice-form Gouraud-shaded triangle mesh (a shading of type 5).
///
/// Drawn in a [`Mask`](crate::mask::Mask) of luminosity, it gives a smooth
/// alpha to what is masked.
#[derive(Debug, Hash, Eq, PartialEq, Clone)]
pub struct Lattice(Arc<Repr>);

impl Lattice {
    /// A new lattice. `grays` has those of the first row first.
    ///
    /// The coordinates are written in 16 bits, between the first and the last.
    ///
    /// Returns an error unless there are two columns and two rows at least, all
    /// finite and rising, and a gray for each crossing.
    pub fn new(columns: Vec<f32>, rows: Vec<f32>, grays: Vec<u8>) -> Result<Self, String> {
        let rises = |side: &[f32]| side.windows(2).all(|pair| pair[0] < pair[1]);
        let bounds = match (&columns[..], &rows[..]) {
            ([left, .., right], [top, .., bottom]) if rises(&columns) && rises(&rows) => {
                Rect::from_ltrb(*left, *top, *right, *bottom)
            }
            _ => None,
        };
        let bounds = bounds
            .filter(|_| i32::try_from(columns.len() * VERTEX).is_ok())
            .filter(|_| Some(grays.len()) == columns.len().checked_mul(rows.len()))
            .ok_or(NOT_A_LATTICE)?;
        Ok(Self(Arc::new(Repr {
            columns,
            rows,
            grays,
            bounds,
        })))
    }

    /// The rectangle between the first and the last columns and rows.
    pub fn bounds(&self) -> Rect {
        self.0.bounds
    }

    /// The vertices, each byte less the one of the row before (the predictor
    /// "Up" of PNG): all but the grays are then the same in every row.
    fn predicted_vertices(&self) -> Vec<u8> {
        const UP: u8 = 2;
        let encoded = |side: &[f32], from: f32, to: f32| -> Vec<[u8; 2]> {
            side.iter()
                .map(|at| (((at - from) / (to - from) * LARGEST).round() as u16).to_be_bytes())
                .collect()
        };
        let Repr {
            columns,
            rows,
            grays,
            bounds,
        } = &*self.0;
        let columns = encoded(columns, bounds.left(), bounds.right());
        let rows = encoded(rows, bounds.top(), bounds.bottom());

        let mut predicted = Vec::with_capacity(rows.len() * (1 + columns.len() * VERTEX));
        let mut before = vec![0; columns.len() * VERTEX];
        for ([y0, y1], grays) in rows.iter().zip(grays.chunks_exact(columns.len())) {
            predicted.push(UP);
            let vertices = columns.iter().zip(grays);
            let row = vertices.flat_map(|([x0, x1], gray)| [*x0, *x1, *y0, *y1, *gray]);
            for (byte, above) in row.zip(&mut before) {
                predicted.push(byte.wrapping_sub(*above));
                *above = byte;
            }
        }
        predicted
    }
}

impl Cacheable for Lattice {
    fn serialize(
        self,
        sc: &mut SerializeContext,
        chunk_container: &mut ChunkContainer,
        root_ref: Ref,
    ) {
        let color_space = luma::color_space(sc.serialize_settings().no_device_cs);
        let color_space = sc.register_colorspace(chunk_container, color_space.into());

        let mut chunk = sc.new_chunk();
        let vertices = self.predicted_vertices();
        let settings = sc.serialize_settings();
        let encoded = FilterStreamBuilder::new_from_binary_data(&vertices).finish(&settings);
        let mut shading = chunk.stream_shading(root_ref, encoded.encoded_data());
        encoded.write_filters(shading.deref_mut().deref_mut());
        // `new_from_binary_data` always deflates, last. The parameters have the
        // form of `Filter`: an array only where it is one.
        let columns = (self.0.columns.len() * VERTEX) as i32;
        let predicted = |mut parameters: DecodeParms| {
            parameters.predictor(Predictor::PngUp).columns(columns);
        };
        let parameters = shading.insert(Name(b"DecodeParms"));
        match encoded.filter_count() {
            1 => predicted(parameters.start()),
            filters => {
                let mut parameters = parameters.array();
                for _ in 1..filters {
                    parameters.push().primitive(pdf_writer::Null);
                }
                predicted(parameters.push().start());
            }
        }

        // `StreamShadingType` is not public in `pdf-writer` 0.15.
        shading.pair(Name(b"ShadingType"), 5);
        set_colorspace(color_space, shading.deref_mut().deref_mut());
        shading.bits_per_coordinate(16);
        shading.bits_per_component(8);
        shading.vertices_per_row(self.0.columns.len() as i32);
        let bounds = self.0.bounds;
        shading.decode([
            bounds.left(),
            bounds.right(),
            bounds.top(),
            bounds.bottom(),
            0.0,
            1.0,
        ]);
        shading.finish();
        chunk_container.streams.shading_functions.push(chunk);
    }
}

impl Resourceable for Lattice {
    type Resource = resource::Shading;
}
