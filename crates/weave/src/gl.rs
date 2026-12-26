//! 織物を canvas に描く所（wasm の時だけ）。WebGL2 を直に使う（`WebGl2RenderingContext`。shader は GLSL ES 3.00 の
//! `weave.vert`・`weave.frag`）。描く物の一覧は `paint.rs` が作り、ここは送って描くだけ。
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{
    HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlBuffer, WebGlProgram, WebGlShader,
    WebGlUniformLocation, WebGlVertexArrayObject,
};

use crate::paint::{FLOATS, NIGHT};

/// 描き手。
pub struct Painter {
    gl: Gl,
    canvas: HtmlCanvasElement,
    program: WebGlProgram,
    _vao: WebGlVertexArrayObject,
    buffer: WebGlBuffer,
    size: WebGlUniformLocation,
    time: WebGlUniformLocation,
    /// 送った頂点の数。
    count: i32,
    /// canvas の CSS の大きさ。
    css: (f32, f32),
}

impl Painter {
    /// `canvas` の WebGL2 を起こし、shader を組む。
    pub fn new(canvas: HtmlCanvasElement) -> Result<Self, JsValue> {
        let gl: Gl = canvas
            .get_context("webgl2")?
            .ok_or("WebGL2 を使えない")?
            .dyn_into()?;
        let vertex = shader(&gl, Gl::VERTEX_SHADER, include_str!("weave.vert"))?;
        let fragment = shader(&gl, Gl::FRAGMENT_SHADER, include_str!("weave.frag"))?;
        let program = gl.create_program().ok_or("program を作れない")?;
        gl.attach_shader(&program, &vertex);
        gl.attach_shader(&program, &fragment);
        gl.link_program(&program);
        if !gl
            .get_program_parameter(&program, Gl::LINK_STATUS)
            .as_bool()
            .unwrap_or(false)
        {
            let log = gl.get_program_info_log(&program).unwrap_or_default();
            return Err(JsValue::from_str(&format!("shader をつなげない: {log}")));
        }
        let vao = gl.create_vertex_array().ok_or("vertex array を作れない")?;
        gl.bind_vertex_array(Some(&vao));
        let buffer = gl.create_buffer().ok_or("buffer を作れない")?;
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
        let stride = (FLOATS * 4) as i32;
        // 位置・四角の中の位置・色・形と明滅（weave.vert の location の順）。
        for (location, size, offset) in [(0, 2, 0), (1, 2, 2), (2, 4, 4), (3, 2, 8)] {
            gl.enable_vertex_attrib_array(location);
            gl.vertex_attrib_pointer_with_i32(location, size, Gl::FLOAT, false, stride, offset * 4);
        }
        let uniform = |name: &str| {
            gl.get_uniform_location(&program, name)
                .ok_or_else(|| JsValue::from_str(&format!("{name} が無い")))
        };
        let (size, time) = (uniform("u_size")?, uniform("u_time")?);
        Ok(Self {
            gl,
            canvas,
            program,
            _vao: vao,
            buffer,
            size,
            time,
            count: 0,
            css: (1.0, 1.0),
        })
    }

    /// 描く物を替える。`width`・`height` は canvas の CSS の大きさ、`ratio` はブラウザの px の比。
    pub fn load(&mut self, floats: &[f32], width: f32, height: f32, ratio: f64) {
        let style = self.canvas.style();
        for (name, value) in [("width", width), ("height", height)] {
            if let Err(error) = style.set_property(name, &format!("{value}px")) {
                web_sys::console::warn_1(&error);
            }
        }
        let scale = ratio.max(1.0) as f32;
        self.canvas.set_width((width * scale).round() as u32);
        self.canvas.set_height((height * scale).round() as u32);
        self.css = (width, height);
        let bytes: Vec<u8> = floats.iter().flat_map(|f| f.to_le_bytes()).collect();
        self.gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.buffer));
        self.gl
            .buffer_data_with_u8_array(Gl::ARRAY_BUFFER, &bytes, Gl::DYNAMIC_DRAW);
        self.count = (floats.len() / FLOATS) as i32;
    }

    /// 描く（`seconds` は明滅に使う時刻）。
    pub fn draw(&self, seconds: f64) {
        let gl = &self.gl;
        gl.viewport(
            0,
            0,
            self.canvas.width() as i32,
            self.canvas.height() as i32,
        );
        gl.clear_color(NIGHT[0], NIGHT[1], NIGHT[2], 1.0);
        gl.clear(Gl::COLOR_BUFFER_BIT);
        gl.use_program(Some(&self.program));
        gl.uniform2f(Some(&self.size), self.css.0, self.css.1);
        gl.uniform1f(Some(&self.time), (seconds % 3600.0) as f32);
        gl.enable(Gl::BLEND);
        // 光る物を足し算で重ねる。
        gl.blend_func(Gl::ONE, Gl::ONE);
        gl.draw_arrays(Gl::TRIANGLES, 0, self.count);
    }
}

fn shader(gl: &Gl, kind: u32, source: &str) -> Result<WebGlShader, JsValue> {
    let shader = gl.create_shader(kind).ok_or("shader を作れない")?;
    gl.shader_source(&shader, source);
    gl.compile_shader(&shader);
    if gl
        .get_shader_parameter(&shader, Gl::COMPILE_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Ok(shader)
    } else {
        let log = gl.get_shader_info_log(&shader).unwrap_or_default();
        Err(JsValue::from_str(&format!("shader を組めない: {log}")))
    }
}
