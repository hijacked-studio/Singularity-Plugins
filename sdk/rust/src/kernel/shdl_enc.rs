//! Binary encoding helpers for `SHDL` v1 opcodes.

use super::shdl_types::{
    GradientStop, KernelPaint, KernelTextureRef, PathCommand, StrokeCap, StrokeJoin, StrokeStyle,
};

pub(super) fn encode_path_cmd(out: &mut Vec<u8>, cmd: PathCommand) {
    match cmd {
        PathCommand::MoveTo(p) => {
            out.push(0);
            push_f32s(out, &p);
        }
        PathCommand::LineTo(p) => {
            out.push(1);
            push_f32s(out, &p);
        }
        PathCommand::QuadTo { ctrl, to } => {
            out.push(2);
            push_f32s(out, &ctrl);
            push_f32s(out, &to);
        }
        PathCommand::CubicTo { ctrl1, ctrl2, to } => {
            out.push(3);
            push_f32s(out, &ctrl1);
            push_f32s(out, &ctrl2);
            push_f32s(out, &to);
        }
        PathCommand::ArcTo {
            center,
            radius,
            start_angle,
            end_angle,
        } => {
            out.push(4);
            push_f32s(out, &center);
            push_f32s(out, &[radius, start_angle, end_angle]);
        }
        PathCommand::Close => out.push(5),
    }
}

pub(super) fn encode_tex(out: &mut Vec<u8>, tex: &KernelTextureRef<'_>) {
    match *tex {
        KernelTextureRef::White => out.push(0),
        KernelTextureRef::DynamicSurface(id) => {
            out.push(1);
            out.extend_from_slice(&id.to_le_bytes());
        }
        KernelTextureRef::ShaderOutput(id) => {
            out.push(2);
            out.extend_from_slice(&id.to_le_bytes());
        }
        KernelTextureRef::PackageAsset(path) => {
            out.push(3);
            push_str(out, path);
        }
        KernelTextureRef::Blob(blob_ref) => {
            out.push(4);
            push_str(out, blob_ref);
        }
    }
}

pub(super) fn encode_opt_paint(out: &mut Vec<u8>, paint: Option<&KernelPaint<'_>>) {
    match paint {
        None => out.push(0),
        Some(p) => {
            out.push(1);
            encode_paint(out, p);
        }
    }
}

pub(super) fn encode_paint(out: &mut Vec<u8>, paint: &KernelPaint<'_>) {
    match paint {
        KernelPaint::Solid(rgba) => {
            out.push(0);
            out.extend_from_slice(rgba);
        }
        KernelPaint::LinearGradient { p0, p1, stops } => {
            out.push(1);
            push_f32s(out, p0);
            push_f32s(out, p1);
            push_stops(out, stops);
        }
        KernelPaint::RadialGradient {
            center,
            radius,
            stops,
        } => {
            out.push(2);
            push_f32s(out, center);
            out.extend_from_slice(&radius.to_le_bytes());
            push_stops(out, stops);
        }
        KernelPaint::ConicGradient {
            center,
            start_angle,
            stops,
        } => {
            out.push(3);
            push_f32s(out, center);
            out.extend_from_slice(&start_angle.to_le_bytes());
            push_stops(out, stops);
        }
    }
}

pub(super) fn encode_opt_stroke(out: &mut Vec<u8>, stroke: Option<StrokeStyle<'_>>) {
    let Some(st) = stroke else {
        out.push(0);
        return;
    };
    out.push(1);
    out.extend_from_slice(&st.width.to_le_bytes());
    encode_paint(out, st.paint);
    out.push(match st.cap {
        StrokeCap::Butt => 0,
        StrokeCap::Round => 1,
        StrokeCap::Square => 2,
    });
    out.push(match st.join {
        StrokeJoin::Miter => 0,
        StrokeJoin::Round => 1,
        StrokeJoin::Bevel => 2,
    });
    let dash_n = st.dash.len().min(32);
    out.push(dash_n as u8);
    for &d in st.dash.iter().take(dash_n) {
        out.extend_from_slice(&d.to_le_bytes());
    }
}

fn push_stops(out: &mut Vec<u8>, stops: &[GradientStop]) {
    out.push(stops.len().min(16) as u8);
    for s in stops.iter().take(16) {
        out.extend_from_slice(&s.offset.to_le_bytes());
        out.extend_from_slice(&s.rgba);
    }
}

pub(super) fn push_str(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&(s.len() as u32).to_le_bytes());
    out.extend_from_slice(s.as_bytes());
}

pub(super) fn push_f32s(out: &mut Vec<u8>, vals: &[f32]) {
    for &v in vals {
        out.extend_from_slice(&v.to_le_bytes());
    }
}
