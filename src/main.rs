use macroquad::prelude::*;

#[macroquad::main("Mon Premier Jeu Rust")]
async fn main() {
    let mut x = 100.0;
    let mut y = 100.0;

    //Un autre composant
    let mut balle_x = 300.0;
    let mut balle_y = 300.0;
    let mut vitesse_x = 4.0;
    let mut vitesse_y = 4.0;

    loop {
        // 1. Gérer les entrées (Input)
        if is_key_down(KeyCode::Right) && x < screen_width() - 50.0 {
            x += 5.0;
        }
        if is_key_down(KeyCode::Left) && x > 0.0 {
            x -= 5.0;
        }
        if is_key_down(KeyCode::Down) && y < screen_height() - 50.0 {
            y += 5.0;
        }
        if is_key_down(KeyCode::Up) && y > 0.0 {
            y -= 5.0;
        }

        // Faire avancer la balle
        balle_x += vitesse_x;
        balle_y += vitesse_y;

        // REBOND DROITE ET GAUCHE
        if balle_x > screen_width() - 20.0 || balle_x < 0.0 {
            vitesse_x *= -1.0; // On inverse la vitesse !
        }

        // REBOND HAUT ET BAS
        if balle_y > screen_height() - 20.0 || balle_y < 0.0 {
            vitesse_y *= -1.0; // On inverse la vitesse !
        }

        if detecter_collision(&x, &y, &balle_x, &balle_y) {
            vitesse_y *= -1.1; // La balle rebondit sur le joueur et accélère un peu !
            balle_y = y - 11.0; // On repositionne la balle pour éviter qu'elle reste "collée"
        }

        clear_background(BLACK);

        draw_rectangle(x, y, 50.0, 50.0, RED);
        draw_circle(balle_x, balle_y, 10.0, BEIGE);

        next_frame().await
    }
}

fn detecter_collision(px: &f32, py: &f32, bx: &f32, by: &f32) -> bool {
    // Si la balle est trop à droite, trop à gauche, trop bas ou trop haut...
    // ...alors il n'y a pas de collision. Sinon, ils se touchent !
    let largeur_joueur = 70.0;
    let rayon_balle = 20.0;

    // Logique simplifiée : est-ce que les zones se croisent ?
    *bx + rayon_balle > *px
        && *bx - rayon_balle < *px + largeur_joueur
        && *by + rayon_balle > *px
        && *by + rayon_balle > *py
        && *by - rayon_balle < *py + largeur_joueur
}
