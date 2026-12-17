//! Запомненные размер и положение безрамочного окна Hub.
//! Значения хранятся рядом с остальными файлами Hub в LOCALAPPDATA.

use hub_backend::ResizeEdge;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};
use tao::{platform::windows::WindowExtWindows, window::Window};
use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowPos, SWP_NOACTIVATE, SWP_NOZORDER};

/// Минимальный размер окна Hub в логических точках.
pub const MIN_WIDTH: f64 = 800.0;
pub const MIN_HEIGHT: f64 = 500.0;
/// Размер окна по умолчанию, как в прежних версиях Hub.
pub const DEFAULT_WIDTH: f64 = 1160.0;
pub const DEFAULT_HEIGHT: f64 = 700.0;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Geometry {
    pub width: f64,
    pub height: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
    #[serde(default)]
    pub fullscreen: bool,
}

impl Geometry {
    fn sane(self) -> bool {
        [self.width, self.height]
            .into_iter()
            .chain(self.x)
            .chain(self.y)
            .all(f64::is_finite)
            && self.width >= 1.0
            && self.height >= 1.0
    }

    /// Ограничивает запомненный размер текущим монитором и минимумом окна.
    pub fn clamped(self, monitor_width: f64, monitor_height: f64) -> Self {
        let monitor_width = monitor_width.max(1.0);
        let monitor_height = monitor_height.max(1.0);
        let width = self.width.clamp(MIN_WIDTH.min(monitor_width), monitor_width);
        let height = self.height.clamp(MIN_HEIGHT.min(monitor_height), monitor_height);
        // Окно должно остаться видимым, даже если прежний монитор отключили.
        let position = |value: Option<f64>, size: f64, available: f64| {
            value.map(|value| value.clamp(-size / 2.0, (available - size / 2.0).max(0.0)))
        };
        Self {
            width,
            height,
            x: position(self.x, width, monitor_width),
            y: position(self.y, height, monitor_height),
            fullscreen: self.fullscreen,
        }
    }
}

pub struct Resize {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    scale: f64,
    min_width: i32,
    min_height: i32,
    edge: ResizeEdge,
    last_bounds: (i32, i32, i32, i32),
}

impl Resize {
    pub fn begin(win: &Window, edge: ResizeEdge) -> Option<Self> {
        if win.fullscreen().is_some() || win.is_maximized() || win.is_minimized() {
            return None;
        }
        let origin = win.outer_position().ok()?;
        let outer = win.outer_size();
        let inner = win.inner_size();
        let scale = win.scale_factor();
        let monitor = win.current_monitor().map(|monitor| monitor.size());
        let width = (MIN_WIDTH * scale).round() as u32;
        let height = (MIN_HEIGHT * scale).round() as u32;
        Some(Self {
            x: origin.x, y: origin.y, width: outer.width as i32, height: outer.height as i32, scale, edge,
            min_width: (monitor.map_or(width, |m| width.min(m.width)) + outer.width.saturating_sub(inner.width)) as i32,
            min_height: (monitor.map_or(height, |m| height.min(m.height)) + outer.height.saturating_sub(inner.height)) as i32,
            last_bounds: (origin.x, origin.y, outer.width as i32, outer.height as i32),
        })
    }

    fn bounds(&self, dx: i32, dy: i32) -> (i32, i32, i32, i32) {
        use ResizeEdge::*;
        let horizontal = match self.edge {
            West | NorthWest | SouthWest => -1,
            East | NorthEast | SouthEast => 1,
            _ => 0,
        };
        let vertical = match self.edge {
            North | NorthWest | NorthEast => -1,
            South | SouthWest | SouthEast => 1,
            _ => 0,
        };
        let dx = (f64::from(dx) * self.scale).round() as i32;
        let dy = (f64::from(dy) * self.scale).round() as i32;
        let width = (self.width + dx * horizontal).max(self.min_width);
        let height = (self.height + dy * vertical).max(self.min_height);
        let x = if horizontal < 0 { self.x + self.width - width } else { self.x };
        let y = if vertical < 0 { self.y + self.height - height } else { self.y };
        (x, y, width, height)
    }

    fn changed_bounds(&self, dx: i32, dy: i32) -> Option<(i32, i32, i32, i32)> {
        let next = self.bounds(dx, dy);
        (next != self.last_bounds).then_some(next)
    }

    pub fn apply(&mut self, win: &Window, dx: i32, dy: i32) -> Result<(), String> {
        if win.fullscreen().is_some() || win.is_maximized() || win.is_minimized() {
            return Ok(());
        }
        let Some(next @ (x, y, width, height)) = self.changed_bounds(dx, dy) else { return Ok(()) };
        let result = unsafe {
            SetWindowPos(win.hwnd() as _, std::ptr::null_mut(), x, y, width, height, SWP_NOACTIVATE | SWP_NOZORDER)
        };
        if result == 0 { return Err(std::io::Error::last_os_error().to_string()); }
        self.last_bounds = next;
        Ok(())
    }
}

pub fn path() -> Result<PathBuf, String> {
    let root = std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA недоступен")?;
    Ok(PathBuf::from(root).join("PanopticonHub").join("window.json"))
}

pub fn read(path: &Path) -> Option<Geometry> {
    let file = fs::File::open(path).ok()?;
    serde_json::from_reader::<_, Geometry>(file.take(512))
        .ok()
        .filter(|geometry| geometry.sane())
}

pub fn write(path: &Path, geometry: Geometry) -> Result<(), String> {
    if !geometry.sane() {
        return Err("Некорректные размеры окна Hub".into());
    }
    let directory = path.parent().ok_or("Некорректный путь настроек окна")?;
    fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    let mut temporary = tempfile::NamedTempFile::new_in(directory).map_err(|error| error.to_string())?;
    serde_json::to_writer(temporary.as_file_mut(), &geometry).map_err(|error| error.to_string())?;
    temporary.as_file().sync_all().map_err(|error| error.to_string())?;
    temporary.persist(path).map_err(|error| error.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_scales_deltas_and_keeps_the_opposite_edge_fixed_at_minimum_size() {
        let mut drag = Resize {
            x: 100, y: 70, width: 1440, height: 900, scale: 1.25,
            min_width: 1000, min_height: 625, edge: ResizeEdge::NorthWest,
            last_bounds: (100, 70, 1440, 900),
        };
        assert_eq!(drag.changed_bounds(0, 0), None);
        assert_eq!(drag.bounds(8, 16), (110, 90, 1430, 880));
        assert_eq!(drag.bounds(500, 500), (540, 345, 1000, 625));
        drag.last_bounds = drag.changed_bounds(500, 500).unwrap();
        assert_eq!(drag.changed_bounds(720, 700), None);
        assert_eq!(drag.changed_bounds(16, 8), Some((120, 80, 1420, 890)));
        let east = Resize { edge: ResizeEdge::East, ..drag };
        assert_eq!(east.bounds(80, 500), (100, 70, 1540, 900));
    }

    #[test]
    fn remembers_the_normal_size_between_runs() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("window.json");
        assert_eq!(read(&file), None);
        let saved = Geometry { width: 1400.0, height: 820.0, x: Some(120.0), y: Some(64.0), fullscreen: true };
        write(&file, saved).unwrap();
        assert_eq!(read(&file), Some(saved));
    }

    #[test]
    fn rejects_broken_values_and_keeps_the_window_on_screen() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("window.json");
        fs::write(&file, br#"{"width":0,"height":700}"#).unwrap();
        assert_eq!(read(&file), None);
        assert!(write(&file, Geometry { width: f64::NAN, height: 700.0, ..Geometry::default() }).is_err());

        let huge = Geometry { width: 5000.0, height: 4000.0, x: Some(9000.0), y: Some(-800.0), fullscreen: false };
        let fitted = huge.clamped(1920.0, 1080.0);
        assert_eq!((fitted.width, fitted.height), (1920.0, 1080.0));
        assert_eq!(fitted.x, Some(960.0));
        assert_eq!(fitted.y, Some(-540.0));

        // Маленький монитор не должен раздувать окно до минимального размера.
        let small = Geometry { width: 1160.0, height: 700.0, ..Geometry::default() }.clamped(760.0, 480.0);
        assert_eq!((small.width, small.height), (760.0, 480.0));
    }
}
