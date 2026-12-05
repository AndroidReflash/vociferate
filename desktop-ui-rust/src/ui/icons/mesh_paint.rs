use eframe::egui::Color32;
use eframe::egui::Painter;
use eframe::egui::Rect;
use eframe::egui::Shape;
use eframe::egui::emath::vec2;
use eframe::egui::epaint::Mesh;
use eframe::egui::epaint::TextureId;
use eframe::egui::epaint::Vertex;

pub fn paint_icon_mesh(
    painter: &Painter,
    rect: Rect,
    tris: &[[(f32, f32); 3]],
    color: Color32,
) {
    let mut mesh = Mesh::default();
    mesh.texture_id = TextureId::default();
    let min = rect.min;
    let size = rect.size();

    for tri in tris {
        for (x, y) in tri {
            mesh.vertices.push(Vertex::untextured(
                min + vec2(x * size.x, y * size.y),
                color,
            ));
        }
    }

    let count = mesh.vertices.len();
    for index in 0..count {
        mesh.indices.push(index as u32);
    }

    painter.add(Shape::mesh(mesh));
}
