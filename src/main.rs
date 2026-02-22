use macroquad::prelude::*;

#[macroquad::main("Mon Premier Jeu Rust")]
async fn main() {
    // --- INITIALISATION (Composants) ---
    let mut x = 100.0;
    let mut y = 100.0;
    let mut score = 0;

    let mut balle_x = 300.0;
    let mut balle_y = 300.0;
    let mut vitesse_x = 4.0;
    let mut vitesse_y = 4.0;

    loop {
        // --- 1. LOGIQUE : Entrées Joueur ---
        if is_key_down(KeyCode::Right) && x < screen_width() - 50.0 {
            x += 7.0;
        }
        if is_key_down(KeyCode::Left) && x > 0.0 {
            x -= 7.0;
        }
        if is_key_down(KeyCode::Down) && y < screen_height() - 50.0 {
            y += 7.0;
        }
        if is_key_down(KeyCode::Up) && y > 0.0 {
            y -= 7.0;
        }

        // --- 2. LOGIQUE : Mouvement Balle & Rebonds Murs ---
        balle_x += vitesse_x;
        balle_y += vitesse_y;

        if balle_x > screen_width() - 10.0 || balle_x < 10.0 {
            vitesse_x *= -1.0;
        }
        if balle_y > screen_height() - 10.0 || balle_y < 10.0 {
            vitesse_y *= -1.0;
        }

        // --- 3. LOGIQUE : Collisions Joueur/Balle ---
        if detecter_collision(x, y, balle_x, balle_y) {
            score += 1;
            if vitesse_y > 0.0 {
                vitesse_y *= -1.1; // Rebond vers le haut + accélération
                balle_y = y - 11.0;
            } else {
                vitesse_y *= -1.1; // Rebond vers le bas
                balle_y = y + 50.0 + 11.0;
            }
        }

        // --- 4. RENDU (Le dessin !) ---
        clear_background(BLACK);

        // Dessiner le score
        draw_text(&format!("Score: {}", score), 20.0, 40.0, 30.0, WHITE);

        // Dessiner le joueur
        draw_rectangle(x, y, 50.0, 50.0, BLUE);

        // Dessiner la balle
        draw_circle(balle_x, balle_y, 10.0, RED);

        // ESSENTIEL : Attend la prochaine image (60 FPS)
        next_frame().await;
    }
}

// Fonction de collision propre (sans emprunts & pour les f32)
fn detecter_collision(px: f32, py: f32, bx: f32, by: f32) -> bool {
    let taille_joueur = 50.0;
    let rayon_balle = 10.0;

    bx + rayon_balle > px && 
    bx - rayon_balle < px + taille_joueur &&
    by + rayon_balle > py && 
    by - rayon_balle < py + taille_joueur
}