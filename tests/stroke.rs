use fontkit::{Error, FontKit};

#[test]
fn thick_stroke_keeps_the_inside_corner_of_a() -> Result<(), Error> {
    let fontkit = FontKit::new();
    fontkit.add_font_from_buffer(include_bytes!("../examples/OpenSans-Italic.ttf").to_vec())?;
    let key = fontkit.keys().pop().unwrap();
    let glyph = fontkit
        .query(&key)
        .unwrap()
        .bitmap('A', 118.0, 10.0)
        .unwrap();
    let (stroke, width) = glyph.stroke_bitmap().unwrap();
    let height = stroke.len() / width as usize;
    let x = 54 + glyph.stroke_x() as usize;
    let y = 49 + glyph.stroke_y() as usize;

    // This pixel beside the filled glyph was nearly transparent with the old
    // stroker.
    assert!(stroke[(height - 1 - y) * width as usize + x] >= 220);
    Ok(())
}
