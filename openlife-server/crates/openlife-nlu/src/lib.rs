//! Joint intent + slot NLU for OpenLife command packs (TacticMap/NLU-Studio export, format 7).
//!
//! Matches `NLU-Studio/scripts/predict.py`: tokenizer → ONNX (`nlu.int8.onnx`) → BIO slots + optional terms.

mod decode;
mod labels;
mod mapper;
mod pack;
mod predict;

pub use decode::{NluParseError, NluResult};
pub use labels::Labels;
pub use mapper::{map_intent_to_actions, MappedAction};
pub use pack::{CommandPack, PackError};
pub use predict::{CommandNlu, PredictError};