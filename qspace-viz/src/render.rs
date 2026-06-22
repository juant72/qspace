//! Color mapping for visualization

use serde::{Serialize, Deserialize};

/// Color map for rendering scalar fields
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorMap {
    /// Name of the color map
    pub name: String,
    /// Color stops: (position, r, g, b) where position is 0-1
    pub stops: Vec<(f64, u8, u8, u8)>,
}

impl ColorMap {
    /// Create a diverging color map (blue-white-red) for Wigner functions
    pub fn diverging() -> Self {
        Self {
            name: "diverging".to_string(),
            stops: vec![
                (0.0, 0, 0, 139),      // Dark blue (negative)
                (0.25, 65, 105, 225),  // Royal blue
                (0.5, 255, 255, 255),  // White (zero)
                (0.75, 255, 99, 71),   // Tomato
                (1.0, 139, 0, 0),      // Dark red (positive)
            ],
        }
    }
    
    /// Create a sequential color map (viridis-like)
    pub fn viridis() -> Self {
        Self {
            name: "viridis".to_string(),
            stops: vec![
                (0.0, 68, 1, 84),
                (0.25, 59, 82, 139),
                (0.5, 33, 145, 140),
                (0.75, 94, 201, 98),
                (1.0, 253, 231, 37),
            ],
        }
    }
    
    /// Create a plasma color map
    pub fn plasma() -> Self {
        Self {
            name: "plasma".to_string(),
            stops: vec![
                (0.0, 13, 8, 135),
                (0.25, 126, 3, 168),
                (0.5, 204, 71, 120),
                (0.75, 248, 149, 64),
                (1.0, 240, 249, 33),
            ],
        }
    }
    
    /// Map a value to RGB color
    pub fn map(&self, value: f64) -> (u8, u8, u8) {
        let t = value.clamp(0.0, 1.0);
        
        // Find surrounding stops
        let mut lower_idx = 0;
        for (i, &(pos, _, _, _)) in self.stops.iter().enumerate() {
            if pos <= t {
                lower_idx = i;
            }
        }
        
        let upper_idx = (lower_idx + 1).min(self.stops.len() - 1);
        
        let (pos_low, r_low, g_low, b_low) = self.stops[lower_idx];
        let (pos_high, r_high, g_high, b_high) = self.stops[upper_idx];
        
        // Interpolate
        let frac = if (pos_high - pos_low).abs() < 1e-10 {
            0.0
        } else {
            (t - pos_low) / (pos_high - pos_low)
        };
        
        let r = (r_low as f64 + frac * (r_high as f64 - r_low as f64)) as u8;
        let g = (g_low as f64 + frac * (g_high as f64 - g_low as f64)) as u8;
        let b = (b_low as f64 + frac * (b_high as f64 - b_low as f64)) as u8;
        
        (r, g, b)
    }
    
    /// Map value with symmetric normalization around zero
    pub fn map_symmetric(&self, value: f64, max_abs: f64) -> (u8, u8, u8) {
        let normalized = (value / max_abs + 1.0) / 2.0;
        self.map(normalized)
    }
}

/// Render a 2D array to RGB image data
pub fn render_to_rgb(
    data: &ndarray::Array2<f64>,
    colormap: &ColorMap,
    symmetric: bool,
) -> Vec<u8> {
    let (rows, cols) = data.dim();
    let mut rgb = Vec::with_capacity(rows * cols * 3);
    
    let (min_val, max_val) = if symmetric {
        let max_abs = data.iter()
            .map(|&v| v.abs())
            .fold(0.0_f64, f64::max);
        (-max_abs, max_abs)
    } else {
        let min = data.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = data.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        (min, max)
    };
    
    let range = max_val - min_val;
    
    for i in 0..rows {
        for j in 0..cols {
            let value = data[[i, j]];
            let normalized = if range.abs() < 1e-15 {
                0.5
            } else {
                (value - min_val) / range
            };
            
            let (r, g, b) = colormap.map(normalized);
            rgb.push(r);
            rgb.push(g);
            rgb.push(b);
        }
    }
    
    rgb
}

/// Convert RGB data to base64 PNG (simplified - just returns raw data info)
pub fn rgb_to_data_url(rgb: &[u8], width: usize, height: usize) -> String {
    // For a full implementation, we'd encode as PNG
    // For now, return a data structure that can be rendered client-side
    format!("data:image/raw;width={};height={};base64,{}", 
            width, height, 
            base64_encode(rgb))
}

/// Simple base64 encoding
fn base64_encode(data: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    
    let mut result = String::new();
    
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = chunk.get(1).copied().unwrap_or(0) as usize;
        let b2 = chunk.get(2).copied().unwrap_or(0) as usize;
        
        result.push(ALPHABET[b0 >> 2] as char);
        result.push(ALPHABET[((b0 & 0x03) << 4) | (b1 >> 4)] as char);
        
        if chunk.len() > 1 {
            result.push(ALPHABET[((b1 & 0x0f) << 2) | (b2 >> 6)] as char);
        } else {
            result.push('=');
        }
        
        if chunk.len() > 2 {
            result.push(ALPHABET[b2 & 0x3f] as char);
        } else {
            result.push('=');
        }
    }
    
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_colormap_interpolation() {
        let cmap = ColorMap::diverging();
        
        // At 0.5 should be white
        let (r, g, b) = cmap.map(0.5);
        assert_eq!((r, g, b), (255, 255, 255));
        
        // At 0.0 should be dark blue
        let (r, g, b) = cmap.map(0.0);
        assert_eq!((r, g, b), (0, 0, 139));
        
        // At 1.0 should be dark red
        let (r, g, b) = cmap.map(1.0);
        assert_eq!((r, g, b), (139, 0, 0));
    }
}
