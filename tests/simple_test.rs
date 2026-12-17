use risio::{imagestreamio::byte_structs::ImageKeyword, prelude::*};

#[test]
fn main() {
    let mut image: ShmImage<u64> = match ShmImage::open("myimname") {
        Ok(img) => img,
        Err(_) => ShmImage::create_new("myimname", &[10, 12]).unwrap(),
    };
    let array = unsafe { image.array() };
    let y = array[0];
    unsafe {
        image
            .modify(|(_, x)| {
                *x = (*x + 1) % 5;
            })
            .unwrap()
    };
    let array = unsafe { image.array() };
    let z = array[0];
    assert_eq!(z, (y + 1) % 5);
    unsafe {
        image.image_mut().kw[0] = ImageKeyword::new_i64(
            "answer",
            42,
            "to the question of life, the universe, and everything.",
        );
    }
    unsafe {
        assert_eq!(image.image().kw[0].get_i64(), 42);
        assert_eq!(image.image().kw[0].get_name().unwrap(), "answer");
        assert_eq!(
            image.image().kw[0].get_comment().unwrap(),
            "to the question of life, the universe, and everything."
        );
    }
}
