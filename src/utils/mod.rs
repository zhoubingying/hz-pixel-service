pub struct HzPixelUtils;
pub struct EnPixelUtils;

use image::{ImageBuffer, Rgb, RgbImage};
use rusttype::{Font, Scale, point};
use std::path::Path;
use std::process::Command;
use image::imageops::FilterType;

impl HzPixelUtils {

    pub fn extract_chinese_pixel(chinese_str: &str, output_filename: &str, font_size: f32) -> Result<String, Box<dyn std::error::Error>>
    {
        let mut result_str = String::from("");

        result_str.push_str("typedef struct {\n");
        result_str.push_str("    unsigned short index;  // 汉字内码（如 0x4e2d 代表“中”）\n");

        result_str.push_str("    unsigned char data[");
        result_str.push_str(((font_size * font_size / 8.0) as usize).to_string().as_str());
        result_str.push_str("]; // 16x16 点阵数据\n");
        result_str.push_str("} Font");
        result_str.push_str(font_size.to_string().as_str());
        result_str.push_str(";\n");
        
        result_str.push_str("\n");            

        result_str.push_str("const Font"); 
        result_str.push_str(font_size.to_string().as_str());
        result_str.push_str(" myFont[] = {\n"); 
        
        for ch in chinese_str.chars() { 
            match Self::extract_single_chinese_pixel(ch, "single_char.png", font_size)
            {
                Ok(csv_str) => {
                    result_str.push_str("    ");
                    result_str.push_str(&csv_str);
                    result_str.push_str(",\n");
                }
                Err(e) => {
                    result_str.push_str("    ");
                    result_str.push_str(&e.to_string());
                    result_str.push_str(",\n");
                    return Err(e);
                }
            }  
        }  

        result_str.push_str("};\n");
        println!("{}", result_str);
        
        Ok(result_str)
    }
    
    
    pub fn extract_single_chinese_pixel(chinese_char: char, output_filename: &str, font_size: f32) -> Result<String, Box<dyn std::error::Error>> {
        // 尝试从系统字体目录加载中文字体
        let font_paths = vec![
            "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
        ];
        
        let font_data = font_paths.iter()
            .find_map(|path| {
                std::fs::read(path).ok()
            })
            .ok_or("无法找到字体文件")?;
        
        let font = Font::try_from_vec(font_data)
            .ok_or("字体数据解析失败")?;
        
        // 设置字体大小
        let scale = Scale::uniform(font_size);
        let v_metrics = font.v_metrics(scale);
        
        // 计算汉字的边界框
        let offset = point(0.0, v_metrics.ascent);

        println!("offset: {:?}", offset);

        let mut min_x = i32::MAX;
        let mut max_x = i32::MIN;
        let mut min_y = i32::MAX;
        let mut max_y = i32::MIN;

        let mut buffer = [0; 4];
        let char_str = chinese_char.encode_utf8(&mut buffer);

        for glyph in font.layout(char_str, scale, offset) {
            if let Some(bounding_box) = glyph.pixel_bounding_box() {
                min_x = min_x.min(bounding_box.min.x);
                max_x = max_x.max(bounding_box.max.x);
                min_y = min_y.min(bounding_box.min.y);
                max_y = max_y.max(bounding_box.max.y);
            }
        }
        
        // 计算图片尺寸（添加一些边距）
        let mut padding: f32 = 0.0;

        if max_x - min_x >= max_y - min_y {
            padding = (font_size - (max_x - min_x) as f32)/2.0;
        }
        else
        {
            padding = (font_size - (max_y - min_y) as f32)/2.0;
        }
        
        if padding < 0.0 {
            padding = 0.0;
        }
        
        
        let width = (((max_x - min_x) as f32 + padding * 2.0) as u32).max(1);
        let height = (((max_y - min_y) as f32 + padding * 2.0) as u32).max(1);
        
        println!("汉字 '{}' 的边界: ({}, {}) 到 ({}, {})", chinese_char, min_x, min_y, max_x, max_y);
        println!("创建图片尺寸: {}x{}", width, height);
        
        // 创建图片
        let mut img: RgbImage = ImageBuffer::new(font_size as u32, font_size as u32);
        
        // 绘制白色背景
        for pixel in img.pixels_mut() {
            *pixel = Rgb([255, 255, 255]);
        }
        
        // 绘制汉字
        let draw_offset = point(padding as f32 - min_x as f32, padding as f32 + v_metrics.ascent - min_y as f32);        
        
        for glyph in font.layout(char_str, scale, draw_offset) {
            println!("glyph: {:?}", glyph);
            if let Some(bounding_box) = glyph.pixel_bounding_box() {
                glyph.draw(|x, y, v| {                
                    let x = x as i32 + bounding_box.min.x;
                    let y = y as i32 + bounding_box.min.y;
                    if x >= 0 && y >= 0 {
                        let x = x as u32;
                        let y = y as u32;
                        if x < img.width() && y < img.height() {
                            let pixel = img.get_pixel_mut(x, y);
                            let alpha = (v * 255.0) as u8;
                            // 黑色文字，白色背景
                            pixel[0] = ((pixel[0] as u16 * (255 - alpha) as u16 + 0 * alpha as u16) / 255) as u8;
                            pixel[1] = ((pixel[1] as u16 * (255 - alpha) as u16 + 0 * alpha as u16) / 255) as u8;
                            pixel[2] = ((pixel[2] as u16 * (255 - alpha) as u16 + 0 * alpha as u16) / 255) as u8;
                        }
                    }
                });
            }
        }
        
        // 保存图片
        let output_path = Path::new(output_filename);
        img.save(output_path)?;        
        println!("单个汉字图片已保存到: {:?}", output_path);   

        let pixels = Self::get_hz_pixels(&img);

        let csv_str = Self::build_csv_iter_hex(&pixels);

        let mut result_str = String::from("'");
        result_str.push_str(&chinese_char.to_string());
        result_str.push_str("',");
        result_str.push_str(&csv_str);
        //result_str.push_str(",");
        println!("result_str:{}", result_str);   
        
        Self::disp_hz_pixels(&result_str, font_size); 
        
        Ok(result_str)
    } 
    
    /*
    pub fn extract_single_chinese_pixel(chinese_char: char, output_filename: &str, font_size: f32) -> Result<String, Box<dyn std::error::Error>> {
        // 尝试从系统字体目录加载中文字体
        let font_paths = vec![
            // 细黑体/常规黑体
            "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",  // 微米黑（较细）
            "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",  // Droid Sans（常规）
            "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",  // Noto Sans CJK Regular
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            // macOS 细体
            "/System/Library/Fonts/PingFang.ttc",  // 苹方（可选字重）
            "/System/Library/Fonts/STHeiti Light.ttc",  // 华文细黑
            // Windows 细体
            "/Windows/Fonts/msyh.ttc",  // 微软雅黑
            "/Windows/Fonts/msyhl.ttc",  // 微软雅黑 Light
            // 备选
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        ];
        
        let font_data = font_paths.iter()
            .find_map(|path| {
                std::fs::read(path).ok()
            })
            .ok_or("无法找到字体文件")?;
        
        let font = Font::try_from_vec(font_data)
            .ok_or("字体数据解析失败")?;        
  
        let target_width = font_size;
        let target_height = font_size;
        
        // 先使用较大的字体绘制，然后缩放
        let scale_factor = 0.8; // 缩放系数，根据实际效果调整
        let draw_font_size = font_size / scale_factor;
        
        let scale = Scale::uniform(draw_font_size);
        let v_metrics = font.v_metrics(scale);
        let offset = point(0.0, v_metrics.ascent);
        
        let mut buffer = [0; 4];
        let char_str = chinese_char.encode_utf8(&mut buffer);
        
        // 计算边界
        let mut min_x = i32::MAX;
        let mut max_x = i32::MIN;
        let mut min_y = i32::MAX;
        let mut max_y = i32::MIN;
        
        for glyph in font.layout(char_str, scale, offset) {
            if let Some(bounding_box) = glyph.pixel_bounding_box() {
                min_x = min_x.min(bounding_box.min.x);
                max_x = max_x.max(bounding_box.max.x);
                min_y = min_y.min(bounding_box.min.y);
                max_y = max_y.max(bounding_box.max.y);
            }
        }
        
        // 创建临时大图
        let temp_width = ((max_x - min_x) as f32 * 1.2) as u32;
        let temp_height = ((max_y - min_y) as f32 * 1.2) as u32;
        let mut temp_img: RgbImage = ImageBuffer::new(temp_width.max(1), temp_height.max(1));
        
        // 清空背景
        for pixel in temp_img.pixels_mut() {
            *pixel = Rgb([255, 255, 255]);
        }
        
        // 绘制到临时图片
        let draw_offset_x = (temp_width as f32 / 2.0) - ((max_x - min_x) as f32 / 2.0) - min_x as f32;
        let draw_offset_y = (temp_height as f32 / 2.0) - ((max_y - min_y) as f32 / 2.0) + v_metrics.ascent - min_y as f32;
        let draw_offset = point(draw_offset_x, draw_offset_y);
        
        for glyph in font.layout(char_str, scale, draw_offset) {
            if let Some(bounding_box) = glyph.pixel_bounding_box() {
                glyph.draw(|x, y, v| {
                    let img_x = (x as i32 + bounding_box.min.x) as u32;
                    let img_y = (y as i32 + bounding_box.min.y) as u32;
                    if img_x < temp_img.width() && img_y < temp_img.height() {
                        let pixel = temp_img.get_pixel_mut(img_x, img_y);
                        let alpha = (v * 255.0) as u8;
                        if alpha > 0 {
                            pixel[0] = 0;
                            pixel[1] = 0;
                            pixel[2] = 0;
                        }
                    }
                });
            }
        }
        
        // 缩放到目标尺寸
        let target_width = font_size as u32;
        let target_height = font_size as u32;
        //let img = image::imageops::resize(&temp_img, target_width, target_height, FilterType::Nearest);

        let img = image::imageops::resize(&temp_img, target_width, target_height, FilterType::Lanczos3);
        
        // 保存图片
        let output_path = Path::new(output_filename);
        img.save(output_path)?;        
        println!("单个汉字图片已保存到: {:?}", output_path);   

        let pixels = Self::get_hz_pixels(&img);

        let csv_str = Self::build_csv_iter_hex(&pixels);

        let mut result_str = String::from("'");
        result_str.push_str(&chinese_char.to_string());
        result_str.push_str("',");
        result_str.push_str(&csv_str);
        //result_str.push_str(",");
        println!("result_str:{}", result_str);   
        
        Self::disp_hz_pixels(&result_str, font_size); 
        
        Ok(result_str)
    }    
    */

    
    fn disp_hz_pixels(str: &str, font_size: f32) {    
        let height = font_size as usize;    
        let width = font_size as usize;

        println!("str:{}", str);
        
        //let trimmed = str.trim_matches('{').trim_matches('}');
        let trimmed = str;
        let _pixel_vect: Vec<u8> = trimmed
            .split(',')
            .skip(1)  // 跳过第一个元素
            .map(|s| u8::from_str_radix(s.trim_start_matches("0x"), 16).unwrap())
            .collect();

        let row = (width as f32 / 8.0).ceil() as usize;    
        for y in (0..height).step_by(1 as usize) { 
            for x in (0..width).step_by(1 as usize) 
            {
                let byte_index = y * row + (x as f32 / 8.0).floor() as usize;   
                let byte = _pixel_vect[byte_index];
                if byte & (1 << (x % 8)) != 0 
                {
                    print!("*");
                } 
                else 
                {
                    print!(" ");
                }
            }
            println!("");
        }  
    }

    pub fn add(a: i32, b: i32) -> i32 {     // For Test  
         a + b
    }     
    

    fn get_hz_pixels(img: &RgbImage) -> Vec<u8> {

        let width = img.width();
        let height = img.height();

        println!("width={}, height={}", width, height);
        let mut pixel_vec = Vec::new();

        for y in (0..height).step_by(1 as usize) {        
            
            let byte_count = (width as f32/8.0).ceil();
            let mut row_vec = vec![0; byte_count as usize];
            
            for x in (0..width).step_by(1 as usize) 
            {
                let pixel = img.get_pixel(x, y);
                let brightness = (pixel[0] as f32 * 0.299 + pixel[1] as f32 * 0.587 + pixel[2] as f32 * 0.114) / 255.0;
                let byte_index = (x as f32 / 8.0).floor() as usize;            
                
                if brightness < 0.7 as f32 {
                    row_vec[byte_index] |= 1 << (x % 8);
                }
            }
            pixel_vec.extend(row_vec);                
        }  

        return pixel_vec;  // 长度可变，不需要指定
    }

    fn build_csv_iter_hex(numbers: &[u8]) -> String {
        numbers.iter()
            .map(|n| format!("{:#04x}", n))  // 十六进制带前缀
            .collect::<Vec<_>>()
            .join(",")
    }

}

impl EnPixelUtils {

    pub fn extract_en_pixel(chinese_str: &str, output_filename: &str, font_size: f32) -> Result<String, Box<dyn std::error::Error>>
    {
        let mut result_str = String::from("");

        result_str.push_str("typedef struct {\n");
        result_str.push_str("    unsigned short index;  \n");

        result_str.push_str("    unsigned char data[");
        result_str.push_str(((font_size * font_size / 8.0) as usize).to_string().as_str());
        result_str.push_str("]; // 16x16 点阵数据\n");
        result_str.push_str("} Font");
        result_str.push_str(font_size.to_string().as_str());
        result_str.push_str(";\n");
        
        result_str.push_str("\n");            

        result_str.push_str("const Font"); 
        result_str.push_str(font_size.to_string().as_str());
        result_str.push_str(" myFont[] = {\n"); 
        
        for ch in chinese_str.chars() { 
            match Self::extract_single_en_pixel(ch, "single_char.png", font_size)
            {
                Ok(csv_str) => {
                    result_str.push_str("    ");
                    result_str.push_str(&csv_str);
                    result_str.push_str(",\n");
                }
                Err(e) => {
                    result_str.push_str("    ");
                    result_str.push_str(&e.to_string());
                    result_str.push_str(",\n");
                    return Err(e);
                }
            }  
        }  

        result_str.push_str("};\n");
        println!("{}", result_str);
        
        Ok(result_str)
    }

    pub fn extract_single_en_pixel(en_char: char, output_filename: &str, font_size: f32) -> Result<String, Box<dyn std::error::Error>> {
        // ... 字体加载代码 ...
        let font_paths = vec![
            // Linux 英文字体
            "/usr/share/fonts/truetype/liberation/LiberationSansNarrow-Regular.ttf",
        ];

        let font_data = font_paths.iter()
            .find_map(|path| {
                std::fs::read(path).ok()
            })
            .ok_or("无法找到字体文件")?;
        
        let font = Font::try_from_vec(font_data)
            .ok_or("字体数据解析失败")?;
        
        // 计算缩放因子
        let target_width = font_size / 2.0;
        let target_height = font_size;
        
        // 先使用较大的字体绘制，然后缩放
        let scale_factor = 0.8; // 缩放系数，根据实际效果调整
        let draw_font_size = font_size / scale_factor;
        
        let scale = Scale::uniform(draw_font_size);
        let v_metrics = font.v_metrics(scale);
        let offset = point(0.0, v_metrics.ascent);
        
        let mut buffer = [0; 4];
        let char_str = en_char.encode_utf8(&mut buffer);
        
        // 计算边界
        let mut min_x = i32::MAX;
        let mut max_x = i32::MIN;
        let mut min_y = i32::MAX;
        let mut max_y = i32::MIN;
        
        for glyph in font.layout(char_str, scale, offset) {
            if let Some(bounding_box) = glyph.pixel_bounding_box() {
                min_x = min_x.min(bounding_box.min.x);
                max_x = max_x.max(bounding_box.max.x);
                min_y = min_y.min(bounding_box.min.y);
                max_y = max_y.max(bounding_box.max.y);
            }
        }
        
        // 创建临时大图
        let temp_width = ((max_x - min_x) as f32 * 1.2) as u32;
        let temp_height = ((max_y - min_y) as f32 * 1.2) as u32;
        let mut temp_img: RgbImage = ImageBuffer::new(temp_width.max(1), temp_height.max(1));
        
        // 清空背景
        for pixel in temp_img.pixels_mut() {
            *pixel = Rgb([255, 255, 255]);
        }// 计算缩放因子
        let target_width = font_size / 2.0;
        let target_height = font_size;
        
        // 先使用较大的字体绘制，然后缩放
        let scale_factor = 0.8; // 缩放系数，根据实际效果调整
        let draw_font_size = font_size / scale_factor;
        
        let scale = Scale::uniform(draw_font_size);
        let v_metrics = font.v_metrics(scale);
        let offset = point(0.0, v_metrics.ascent);
        
        let mut buffer = [0; 4];
        let char_str = en_char.encode_utf8(&mut buffer);
        
        // 计算边界
        let mut min_x = i32::MAX;
        let mut max_x = i32::MIN;
        let mut min_y = i32::MAX;
        let mut max_y = i32::MIN;
        
        for glyph in font.layout(char_str, scale, offset) {
            if let Some(bounding_box) = glyph.pixel_bounding_box() {
                min_x = min_x.min(bounding_box.min.x);
                max_x = max_x.max(bounding_box.max.x);
                min_y = min_y.min(bounding_box.min.y);
                max_y = max_y.max(bounding_box.max.y);
            }
        }
        
        // 创建临时大图
        let temp_width = ((max_x - min_x) as f32 * 1.2) as u32;
        let temp_height = ((max_y - min_y) as f32 * 1.2) as u32;
        let mut temp_img: RgbImage = ImageBuffer::new(temp_width.max(1), temp_height.max(1));
        
        // 清空背景
        for pixel in temp_img.pixels_mut() {
            *pixel = Rgb([255, 255, 255]);
        }
        
        // 绘制到临时图片
        let draw_offset_x = (temp_width as f32 / 2.0) - ((max_x - min_x) as f32 / 2.0) - min_x as f32;
        let draw_offset_y = (temp_height as f32 / 2.0) - ((max_y - min_y) as f32 / 2.0) + v_metrics.ascent - min_y as f32;
        let draw_offset = point(draw_offset_x, draw_offset_y);
        
        for glyph in font.layout(char_str, scale, draw_offset) {
            if let Some(bounding_box) = glyph.pixel_bounding_box() {
                glyph.draw(|x, y, v| {
                    let img_x = (x as i32 + bounding_box.min.x) as u32;
                    let img_y = (y as i32 + bounding_box.min.y) as u32;
                    if img_x < temp_img.width() && img_y < temp_img.height() {
                        let pixel = temp_img.get_pixel_mut(img_x, img_y);
                        let alpha = (v * 255.0) as u8;
                        if alpha > 0 {
                            pixel[0] = 0;
                            pixel[1] = 0;
                            pixel[2] = 0;
                        }
                    }
                });
            }
        }
        
        // 缩放到目标尺寸
        let target_width = (font_size / 2.0) as u32;
        let target_height = font_size as u32;
        let img = image::imageops::resize(&temp_img, target_width, target_height, FilterType::Nearest);
        
        // 保存图片
        let output_path = Path::new(output_filename);
        img.save(output_path)?;
        
        // 绘制到临时图片
        let draw_offset_x = (temp_width as f32 / 2.0) - ((max_x - min_x) as f32 / 2.0) - min_x as f32;
        let draw_offset_y = (temp_height as f32 / 2.0) - ((max_y - min_y) as f32 / 2.0) + v_metrics.ascent - min_y as f32;
        let draw_offset = point(draw_offset_x, draw_offset_y);
        
        for glyph in font.layout(char_str, scale, draw_offset) {
            if let Some(bounding_box) = glyph.pixel_bounding_box() {
                glyph.draw(|x, y, v| {
                    let img_x = (x as i32 + bounding_box.min.x) as u32;
                    let img_y = (y as i32 + bounding_box.min.y) as u32;
                    if img_x < temp_img.width() && img_y < temp_img.height() {
                        let pixel = temp_img.get_pixel_mut(img_x, img_y);
                        let alpha = (v * 255.0) as u8;
                        if alpha > 0 {
                            pixel[0] = 0;
                            pixel[1] = 0;
                            pixel[2] = 0;
                        }
                    }
                });
            }
        }
        
        // 缩放到目标尺寸
        let target_width = (font_size / 2.0) as u32;
        let target_height = font_size as u32;
        let img = image::imageops::resize(&temp_img, target_width, target_height, FilterType::Nearest);
        
        // 保存图片
        let output_path = Path::new(output_filename);
        img.save(output_path)?;
        
        // 获取像素数据（需要对缩放后的图片进行处理）
        let pixels = Self::get_en_pixels(&img);
        let csv_str = Self::build_csv_iter_hex(&pixels);
        
        // ... 其余代码 ...
        let mut result_str = String::from("'");
        result_str.push_str(&en_char.to_string());
        result_str.push_str("',");
        result_str.push_str(&csv_str);
        println!("result_str:{}", result_str);
        
        Self::disp_en_pixels(&result_str, font_size);
        
        Ok(result_str)
    }

    pub fn add(a: i32, b: i32) -> i32 {      
        a + b
    }   
    
    fn disp_en_pixels(str: &str, font_size: f32) {    
        let height = font_size as usize;    
        let width = font_size as usize / 2;

        println!("str:{}", str);
        
        //let trimmed = str.trim_matches('{').trim_matches('}');
        let trimmed = str;
        let _pixel_vect: Vec<u8> = trimmed
            .split(',')
            .skip(1)  // 跳过第一个元素
            .map(|s| u8::from_str_radix(s.trim_start_matches("0x"), 16).unwrap())
            .collect();

        let row = (width as f32 / 8.0).ceil() as usize;    
        for y in (0..height).step_by(1 as usize) { 
            for x in (0..width).step_by(1 as usize) 
            {
                let byte_index = y * row + (x as f32 / 8.0).floor() as usize;   
                let byte = _pixel_vect[byte_index];
                if byte & (1 << (x % 8)) != 0 
                {
                    print!("*");
                } 
                else 
                {
                    print!(" ");
                }
            }
            println!("");
        }  
    }

    fn get_en_pixels(img: &RgbImage) -> Vec<u8> {

        let width = img.width();
        let height = img.height();

        println!("width={}, height={}", width, height);
        let mut pixel_vec = Vec::new();

        for y in (0..height).step_by(1 as usize) {        
            
            let byte_count = (width as f32/8.0).ceil();
            let mut row_vec = vec![0; byte_count as usize];
            
            for x in (0..width).step_by(1 as usize) 
            {
                let pixel = img.get_pixel(x, y);
                let brightness = (pixel[0] as f32 * 0.299 + pixel[1] as f32 * 0.587 + pixel[2] as f32 * 0.114) / 255.0;
                let byte_index = (x as f32 / 8.0).floor() as usize;            
                
                if brightness < 0.7 as f32 {
                    row_vec[byte_index] |= 1 << (x % 8);
                }
            }
            pixel_vec.extend(row_vec);                
        }  

        return pixel_vec;  // 长度可变，不需要指定
    }

    fn build_csv_iter_hex(numbers: &[u8]) -> String {
        numbers.iter()
            .map(|n| format!("{:#04x}", n))  // 十六进制带前缀
            .collect::<Vec<_>>()
            .join(",")
    }

}