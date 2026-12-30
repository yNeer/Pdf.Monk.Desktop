//! Dynamic PDF Monk Tool Registry matching Android PdfToolType & PdfToolRegistry.
//! Always compute visible tool counts from `PDF_TOOLS.len()` — never hardcode.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolCategory {
    All,
    OrganizePages,
    EditRedact,
    SignForms,
    Convert,
    CreateDesign,
    OcrOptimize,
    SecurityCompare,
}

impl ToolCategory {
    pub const ALL: [ToolCategory; 8] = [
        ToolCategory::All,
        ToolCategory::OrganizePages,
        ToolCategory::EditRedact,
        ToolCategory::SignForms,
        ToolCategory::Convert,
        ToolCategory::CreateDesign,
        ToolCategory::OcrOptimize,
        ToolCategory::SecurityCompare,
    ];

    pub fn title(self) -> &'static str {
        match self {
            ToolCategory::All => "All",
            ToolCategory::OrganizePages => "Organize & Pages",
            ToolCategory::EditRedact => "Edit, Annotate & Redact",
            ToolCategory::SignForms => "Signatures & Forms",
            ToolCategory::Convert => "Convert To & From PDF",
            ToolCategory::CreateDesign => "Create & Design",
            ToolCategory::OcrOptimize => "OCR, Color & Optimize",
            ToolCategory::SecurityCompare => "Security & Compare",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ToolSpec {
    pub id: &'static str,
    pub title: &'static str,
    pub short_title: &'static str,
    pub subtitle: &'static str,
    pub badge: &'static str,
    pub category: ToolCategory,
    pub step_hint: &'static str,
    pub chain_targets: &'static [&'static str],
    pub keywords: &'static [&'static str],
}

pub const PDF_TOOLS: &[ToolSpec] = &[
    // 1. Organize & Pages
    ToolSpec { id: "MERGE", title: "Merge PDFs", short_title: "Merge", subtitle: "Combine multiple PDFs in any custom order", badge: "Combine", category: ToolCategory::OrganizePages, step_hint: "Pick 2+ PDFs -> Arrange order -> Merge -> Chain or Export", chain_targets: &["PAGE_NUMBERS", "COMPRESS", "WATERMARK", "PROTECT"], keywords: &["combine", "join", "append", "merge"] },
    ToolSpec { id: "SPLIT", title: "Split & Extract", short_title: "Split", subtitle: "Split by range, fixed interval, even/odd, or manual points", badge: "Even/Odd", category: ToolCategory::OrganizePages, step_hint: "Pick PDF -> Choose range / interval / even-odd -> Split", chain_targets: &["COMPRESS", "SIGN", "PROTECT", "WATERMARK"], keywords: &["range", "even", "odd", "extract", "interval"] },
    ToolSpec { id: "ORGANIZE", title: "Page Organizer", short_title: "Organize", subtitle: "Reorder, rotate single or all pages, duplicate or delete", badge: "Visual", category: ToolCategory::OrganizePages, step_hint: "Pick PDF -> Rotate, reorder, or remove pages -> Rebuild", chain_targets: &["PAGE_NUMBERS", "COMPRESS", "SIGN", "PROTECT"], keywords: &["sort", "reorder", "rotate", "delete", "duplicate"] },
    ToolSpec { id: "RESIZE_NUP", title: "Resize & N-Up Pages", short_title: "Resize / N-Up", subtitle: "Convert to A4, Letter, custom size or 2-up / 4-up sheets", badge: "N-Up", category: ToolCategory::OrganizePages, step_hint: "Pick PDF -> Set target size & pages per sheet -> Rebuild", chain_targets: &["COMPRESS", "PAGE_NUMBERS", "WATERMARK"], keywords: &["a4", "letter", "legal", "nup", "resize"] },
    ToolSpec { id: "BOOKLET_POSTER", title: "Booklet & Poster Print", short_title: "Booklet", subtitle: "Create folded saddle-stitch booklets or 2x2 poster tile prints", badge: "Impose", category: ToolCategory::OrganizePages, step_hint: "Pick PDF -> Choose Booklet or 2x2 Poster Print -> Generate", chain_targets: &["PAGE_NUMBERS", "COMPRESS", "PDF_TO_IMAGES"], keywords: &["booklet", "poster", "tile", "impose"] },
    ToolSpec { id: "CROP_PDF", title: "Crop PDF (Auto & Manual)", short_title: "Crop PDF", subtitle: "Independent 4-corner quad drag with perspective warp on save", badge: "Auto/Manual", category: ToolCategory::OrganizePages, step_hint: "Pick PDF -> Drag 4 corners or Auto Crop -> Apply to page or all", chain_targets: &["COMPRESS", "RESIZE_NUP", "WATERMARK"], keywords: &["crop", "trim", "margin", "quad", "warp"] },
    // 2. Edit, Annotate & Redact
    ToolSpec { id: "REDACT", title: "Redact PDF", short_title: "Redact", subtitle: "Burn permanent black or white redaction boxes over sensitive areas", badge: "Permanent", category: ToolCategory::EditRedact, step_hint: "Pick PDF -> Set redaction box & color -> Burn & Rasterize", chain_targets: &["COMPRESS", "WATERMARK", "PROTECT"], keywords: &["redact", "censor", "blackout", "privacy"] },
    ToolSpec { id: "WATERMARK", title: "Watermark Studio", short_title: "Watermark", subtitle: "Text or Image stamp with opacity, tiled grid & page borders", badge: "Stamp", category: ToolCategory::EditRedact, step_hint: "Choose Text | Image, opacity, grid & borders -> Apply", chain_targets: &["FLATTEN", "COMPRESS", "PROTECT"], keywords: &["watermark", "stamp", "border", "image", "overlay"] },
    ToolSpec { id: "PAGE_NUMBERS", title: "Header, Footer & Numbers", short_title: "Numbering", subtitle: "Stamp Page X of Y and custom header/footer across pages", badge: "Layout", category: ToolCategory::EditRedact, step_hint: "Pick PDF -> Add header/footer & Page X of Y -> Apply", chain_targets: &["WATERMARK", "COMPRESS", "PROTECT"], keywords: &["header", "footer", "number", "pagination"] },
    ToolSpec { id: "BOOKMARKS_TOC", title: "Bookmarks & TOC", short_title: "Bookmarks", subtitle: "Generate PDF outline bookmarks and optional Table of Contents", badge: "Outline", category: ToolCategory::EditRedact, step_hint: "Pick PDF -> Add Title:Page outline entries -> Embed TOC", chain_targets: &["PAGE_NUMBERS", "PROTECT", "COMPRESS"], keywords: &["bookmark", "outline", "toc", "index"] },
    // 3. Signatures & Forms
    ToolSpec { id: "SIGN", title: "Sign PDF", short_title: "Sign PDF", subtitle: "Draw, type, or pick a signature image with copy-to-all pages", badge: "3 Modes", category: ToolCategory::SignForms, step_hint: "Pick PDF -> Draw, type, or pick signature -> Single or All pages", chain_targets: &["FLATTEN", "PROTECT", "COMPRESS"], keywords: &["signature", "draw", "type", "initial"] },
    ToolSpec { id: "FORMS_STUDIO", title: "Forms Fill & Builder", short_title: "PDF Forms", subtitle: "Fill or flatten existing fields and add text, checkbox or date fields", badge: "Fillable", category: ToolCategory::SignForms, step_hint: "Pick PDF -> Fill existing form or add fields -> Save", chain_targets: &["SIGN", "FLATTEN", "PROTECT"], keywords: &["form", "acroform", "checkbox", "fill"] },
    // 4. Convert To & From PDF
    ToolSpec { id: "IMAGES_TO_PDF", title: "Images to PDF", short_title: "Img -> PDF", subtitle: "JPG, PNG, WebP to PDF with margin, orientation & scan filters", badge: "Scanner", category: ToolCategory::Convert, step_hint: "Pick photos -> Margins, orientation & filter -> Build PDF", chain_targets: &["OCR_SCAN", "COMPRESS", "PROTECT"], keywords: &["jpg", "png", "webp", "photo"] },
    ToolSpec { id: "PDF_TO_IMAGES", title: "PDF to Images / ZIP", short_title: "PDF -> Img", subtitle: "Render PNG or JPG pages with DPI control & grayscale toggle", badge: "PNG/JPG", category: ToolCategory::Convert, step_hint: "Pick PDF -> PNG/JPG, DPI width & grayscale -> Export", chain_targets: &[], keywords: &["png", "jpg", "render", "zip"] },
    ToolSpec { id: "DOC_TO_PDF", title: "Docs to PDF", short_title: "Doc -> PDF", subtitle: "Convert DOCX, ODT, EPUB, Markdown, HTML, CSV, JSON, TXT", badge: "8 Formats", category: ToolCategory::Convert, step_hint: "Pick document -> Paper preset -> Convert offline", chain_targets: &["PAGE_NUMBERS", "WATERMARK", "SIGN"], keywords: &["docx", "odt", "epub", "markdown", "html", "csv"] },
    ToolSpec { id: "PDF_TO_DOCS", title: "Extract & Export Text", short_title: "PDF -> Text", subtitle: "Export PDF content to DOCX, Markdown, HTML, TXT, CSV, or JSON", badge: "6 Formats", category: ToolCategory::Convert, step_hint: "Pick PDF -> Select format -> Extract & Copy", chain_targets: &[], keywords: &["word", "docx", "markdown", "txt", "json"] },
    ToolSpec { id: "IMAGE_CONVERTER", title: "Image Studio", short_title: "Image", subtitle: "Crop, rotate, compress to exact KB, resize & convert JPG, PNG, WebP", badge: "Crop & KB", category: ToolCategory::Convert, step_hint: "Crop -> Continue -> Rotate/B&W -> Continue -> Compress -> Save", chain_targets: &["IMAGES_TO_PDF", "WATERMARK"], keywords: &["image", "crop", "rotate", "compress", "kb", "png", "jpg"] },
    // 5. Create & Design
    ToolSpec { id: "CAMERA_SCAN", title: "Live Camera Page Scanner", short_title: "Camera Scan", subtitle: "Auto paper corner detect, ID front+back combine & HQ save", badge: "Live Scan", category: ToolCategory::CreateDesign, step_hint: "Capture or import photo -> 4-corner crop -> HQ toggle -> Save", chain_targets: &["OCR_SCAN", "COMPRESS", "SIGN"], keywords: &["camera", "scan", "id card", "deskew"] },
    ToolSpec { id: "LETTER_STUDIO", title: "Word & Canvas Studio", short_title: "Write & Design", subtitle: "Create letters, applications & flyers with text, photos & signatures", badge: "Rich Studio", category: ToolCategory::CreateDesign, step_hint: "Pick layout -> Edit text blocks & signature -> Export PDF", chain_targets: &["WATERMARK", "COMPRESS", "PROTECT"], keywords: &["letter", "flyer", "editor", "canvas"] },
    ToolSpec { id: "CREATE_PDF", title: "Write PDF from Scratch", short_title: "Create PDF", subtitle: "Author styled PDFs from templates or rich Markdown offline", badge: "Markdown", category: ToolCategory::CreateDesign, step_hint: "Load template or write text/Markdown -> Generate PDF", chain_targets: &["PAGE_NUMBERS", "WATERMARK", "SIGN"], keywords: &["write", "markdown", "create", "author"] },
    ToolSpec { id: "PHOTO_COLLAGE", title: "Passport & Photo Grid", short_title: "Photo Grid", subtitle: "Arrange passport ID photos with cut marks or 2x2 / 3x2 collages", badge: "Cut Marks", category: ToolCategory::CreateDesign, step_hint: "Pick photos -> Passport Grid or 2x2/3x2 -> Build PDF", chain_targets: &["COMPRESS", "PDF_TO_IMAGES"], keywords: &["passport", "collage", "grid", "id"] },
    ToolSpec { id: "QR_STAMP", title: "QR Code Generator & Stamp", short_title: "QR Stamp", subtitle: "Create UPI payment or URL QR codes and embed onto any PDF", badge: "UPI + QR", category: ToolCategory::CreateDesign, step_hint: "Enter URL or UPI link -> Preview QR -> Stamp PDF", chain_targets: &["FLATTEN", "PROTECT"], keywords: &["qr", "upi", "payment", "barcode"] },
    // 6. OCR, Color & Optimize
    ToolSpec { id: "COMPRESS", title: "Compress PDF", short_title: "Compress", subtitle: "Reduce PDF size via quality & DPI resampling offline", badge: "Size Saver", category: ToolCategory::OcrOptimize, step_hint: "Pick PDF -> Tune quality & DPI -> Compress", chain_targets: &["PROTECT", "WATERMARK", "SIGN"], keywords: &["shrink", "size", "dpi", "optimize"] },
    ToolSpec { id: "OCR_SCAN", title: "Offline OCR & Searchable", short_title: "OCR Scan", subtitle: "Recognize text offline using downloadable language packs", badge: "Offline OCR", category: ToolCategory::OcrOptimize, step_hint: "Pick PDF -> Choose language pack -> Extract text", chain_targets: &["COMPRESS", "PDF_TO_DOCS", "PROTECT"], keywords: &["ocr", "recognize", "searchable", "tesseract"] },
    ToolSpec { id: "FLATTEN", title: "Color Modes & Flatten", short_title: "Color Modes", subtitle: "Flatten layers or convert to Grayscale, 1-bit B&W, or Inverted Dark", badge: "4 Modes", category: ToolCategory::OcrOptimize, step_hint: "Pick PDF -> Flatten, Grayscale, B&W, or Dark Invert", chain_targets: &["COMPRESS", "PROTECT"], keywords: &["flatten", "grayscale", "invert", "dark"] },
    // 7. Security & Compare
    ToolSpec { id: "PROTECT", title: "Protect PDF", short_title: "Lock PDF", subtitle: "AES-128 password lock with print, copy & edit permissions", badge: "AES-128", category: ToolCategory::SecurityCompare, step_hint: "Pick PDF -> Set passwords & permissions -> Lock", chain_targets: &[], keywords: &["password", "encrypt", "aes", "lock"] },
    ToolSpec { id: "UNLOCK", title: "Unlock PDF", short_title: "Unlock", subtitle: "Decrypt password-protected PDFs when authorized", badge: "Decrypt", category: ToolCategory::SecurityCompare, step_hint: "Pick locked PDF -> Enter password -> Decrypt", chain_targets: &["ORGANIZE", "SIGN", "COMPRESS"], keywords: &["decrypt", "remove password", "unlock"] },
    ToolSpec { id: "METADATA", title: "Metadata & Inspector", short_title: "Inspect", subtitle: "Inspect PDF internals and edit Title, Author & Keywords", badge: "Metadata", category: ToolCategory::SecurityCompare, step_hint: "Pick PDF -> Edit Title, Author & Keywords -> Save", chain_targets: &["PROTECT", "COMPRESS"], keywords: &["title", "author", "keywords", "info"] },
    ToolSpec { id: "COMPARE", title: "Compare Two PDFs", short_title: "Compare", subtitle: "Zoomable fullscreen visual diff & side-by-side comparison export", badge: "Visual Diff", category: ToolCategory::SecurityCompare, step_hint: "Pick File 1 & File 2 -> Diff | Split | File 1 | File 2", chain_targets: &[], keywords: &["diff", "compare", "visual", "split"] },
    ToolSpec { id: "VERIFY_SIGNATURE", title: "Verify Digital Signature", short_title: "Verify Sign", subtitle: "Offline PKCS#7 check, green-tick status & Verification Certificate PDF", badge: "Green Tick", category: ToolCategory::SecurityCompare, step_hint: "Pick signed PDF -> Inspect certificate -> Export report", chain_targets: &["METADATA", "PROTECT"], keywords: &["verify", "signature", "pkcs7", "cms"] },
];

pub fn tool_by_id(id: &str) -> Option<&'static ToolSpec> {
    PDF_TOOLS.iter().find(|t| t.id == id)
}

pub fn matches_query(spec: &ToolSpec, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    spec.title.to_lowercase().contains(&q)
        || spec.short_title.to_lowercase().contains(&q)
        || spec.subtitle.to_lowercase().contains(&q)
        || spec.badge.to_lowercase().contains(&q)
        || spec.category.title().to_lowercase().contains(&q)
        || spec.keywords.iter().any(|k| k.contains(&q))
}
