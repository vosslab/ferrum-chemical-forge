//! Default resource ceilings and request constructors for local exports.

use crate::pdf_backend::{
    PdfOutputBudgetV1, PdfPlanComplexityBudgetV1, PdfRenderError, PdfRenderRequestV1,
};
use crate::png_backend::{PngBackgroundV1, PngOutputBudgetV1, PngPixelSizeV1, PngRenderRequestV1};

/// Maximum completed SVG bytes returned by the first local render profile.
pub const LOCAL_SVG_COMPLETED_BYTES_V1: usize = 64 * 1024 * 1024;
/// Maximum completed PDF bytes under the ordinary local V1 policy.
pub const LOCAL_PDF_COMPLETED_BYTES_V1: usize = 64 * 1024 * 1024;
/// Maximum counted PDF traversal items under the ordinary local V1 policy.
pub const LOCAL_PDF_PLAN_ITEMS_V1: usize = 1024 * 1024;
/// Maximum lowered PDF path commands under the ordinary local V1 policy.
pub const LOCAL_PDF_DRAW_PATH_COMMANDS_V1: usize = 8 * 1024 * 1024;
/// Maximum pre-allocation RGBA bytes under the ordinary local V1 policy.
pub const LOCAL_PNG_RAW_RGBA_BYTES_V1: usize = 256 * 1024 * 1024;
/// Maximum completed PNG bytes under the ordinary local V1 policy.
pub const LOCAL_PNG_ENCODED_BYTES_V1: usize = 64 * 1024 * 1024;

/// Build the ordinary local PDF policy from explicit output and traversal caps.
///
/// The request sets the exclusion report budget to zero, which admits plans
/// with no named root exclusions.
///
/// # Errors
///
/// Returns [`PdfRenderError::InvalidOutputBudget`] when `max_completed_bytes` is zero.
pub fn local_pdf_render_request_v1(
    max_completed_bytes: usize,
    max_plan_items: usize,
    max_draw_path_commands: usize,
) -> Result<PdfRenderRequestV1, PdfRenderError> {
    Ok(PdfRenderRequestV1 {
        output: PdfOutputBudgetV1::new(max_completed_bytes)?,
        complexity: PdfPlanComplexityBudgetV1 {
            max_plan_items,
            max_draw_path_commands,
            max_exclusion_report_bytes: 0,
        },
    })
}

/// Build one local PNG request from exact caller-owned raster facts and caps.
#[must_use]
pub const fn local_png_render_request_v1(
    pixels: PngPixelSizeV1,
    background: PngBackgroundV1,
    max_raw_rgba_bytes: usize,
    max_encoded_bytes: usize,
) -> PngRenderRequestV1 {
    PngRenderRequestV1 {
        pixels,
        background,
        budget: PngOutputBudgetV1 {
            max_raw_rgba_bytes,
            max_encoded_bytes,
        },
    }
}
