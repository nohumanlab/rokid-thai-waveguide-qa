use crate::thai_shape::{NOTO_THAI_BOLD, NOTO_THAI_REGULAR};
use crate::QaError;
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Tree};
use std::path::Path;

static NOTO_SC_SUBSET: &[u8] = include_bytes!("../assets/fonts/NotoSansSC-Subset.ttf");

/// Rasterize an SVG HUD preview card into an encoded PNG byte buffer using Pure-Rust
/// `resvg` + `rustybuzz` OpenType Thai GSUB/GPOS shaping with embedded NotoSansThai fonts.
pub fn render_svg_to_png(svg: &str) -> Result<Vec<u8>, QaError> {
    let mut opt = Options::default();
    {
        let db = opt.fontdb_mut();
        db.load_font_data(NOTO_THAI_REGULAR.to_vec());
        db.load_font_data(NOTO_THAI_BOLD.to_vec());
        db.load_font_data(NOTO_SC_SUBSET.to_vec());

        // Load clean Latin/Monospace system fonts if available (avoid directory scan bloat).
        for sys_font in [
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf",
        ] {
            let p = Path::new(sys_font);
            if p.exists() {
                let _ = db.load_font_file(p);
            }
        }
        db.set_sans_serif_family("Noto Sans Thai");
        db.set_monospace_family("DejaVu Sans Mono");
    }

    let tree = Tree::from_str(svg, &opt).map_err(|e| QaError::SvgParse(e.to_string()))?;
    let size = tree.size().to_int_size();
    let mut pixmap = Pixmap::new(size.width(), size.height())
        .ok_or_else(|| QaError::PngRender("failed to allocate pixmap".to_string()))?;

    resvg::render(&tree, Transform::default(), &mut pixmap.as_mut());
    pixmap
        .encode_png()
        .map_err(|e| QaError::PngRender(e.to_string()))
}
