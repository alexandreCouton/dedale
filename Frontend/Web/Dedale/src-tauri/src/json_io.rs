use crate::db::{self};
use crate::utils;
use rfd::FileDialog;
use serde::{Deserialize, Serialize};
use sqlx::Row;
use tauri::AppHandle;
use uuid::Uuid;

/// Structure complète d'un événement exporté en JSON
#[derive(Debug, Serialize, Deserialize)]
pub struct EventExport {
    pub version: String,
    pub event: EventData,
    pub zones: Vec<ZoneData>,
    pub parcours: Vec<ParcoursData>,
    pub points: Vec<PointData>,
    pub interests: Vec<InterestData>,
    pub equipements: Vec<EquipementData>,
    pub teams: Vec<TeamData>,
    pub equipment_types: Vec<TypeData>,
    pub obstacle_types: Vec<ObstacleTypeData>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EventData {
    pub id: String,
    pub name: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ZoneData {
    pub id: String,
    pub name: Option<String>,
    pub color: Option<String>,
    pub description: Option<String>,
    pub geometry_json: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ParcoursData {
    pub id: String,
    pub name: Option<String>,
    pub color: Option<String>,
    pub start_time: Option<i64>,
    pub speed_low: Option<f64>,
    pub speed_high: Option<f64>,
    pub geometry_json: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PointData {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub name: Option<String>,
    pub comment: Option<String>,
    pub r#type: Option<String>,
    pub status: Option<bool>,
    pub pictures: Vec<PictureData>,
    pub obstacles: Vec<ObstacleData>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PictureData {
    pub id: i64,
    pub image: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ObstacleData {
    pub id: String,
    pub type_id: String,
    pub number: Option<i32>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub width: Option<f64>,
    pub length: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InterestData {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EquipementData {
    pub id: String,
    pub type_id: String,
    pub quantity: Option<i32>,
    pub length_per_unit: Option<i32>,
    pub description: Option<String>,
    pub date_pose: Option<String>,
    pub date_depose: Option<String>,
    pub coordinates: Vec<CoordinateData>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CoordinateData {
    pub x: f64,
    pub y: f64,
    pub order_index: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TeamData {
    pub id: String,
    pub name: Option<String>,
    pub members: Vec<PersonData>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PersonData {
    pub id: String,
    pub firstname: Option<String>,
    pub lastname: Option<String>,
    pub email: Option<String>,
    pub phone_number: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TypeData {
    pub id: String,
    pub name: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ObstacleTypeData {
    pub id: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub width: Option<f64>,
    pub length: Option<f64>,
}

// ============================================
// EXPORT JSON
// ============================================

#[tauri::command]
pub async fn export_event_json(app: AppHandle, event_id: String) -> Result<String, String> {
    let pool = db::get_db_pool(&app).await?;

    // 1. Récupérer l'événement
    let event_row = sqlx::query("SELECT id, name, start_date, end_date FROM event WHERE id = ?")
        .bind(&event_id)
        .fetch_optional(&pool)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("Événement '{}' introuvable", event_id))?;

    let event = EventData {
        id: event_row.get("id"),
        name: event_row.get("name"),
        start_date: event_row.get("start_date"),
        end_date: event_row.get("end_date"),
    };

    // 2. Zones
    let zone_rows = sqlx::query(
        "SELECT id, name, color, description, geometry_json FROM zone WHERE event_id = ?",
    )
    .bind(&event_id)
    .fetch_all(&pool)
    .await
    .map_err(|e| e.to_string())?;

    let zones: Vec<ZoneData> = zone_rows
        .into_iter()
        .map(|r| ZoneData {
            id: r.get("id"),
            name: r.get("name"),
            color: r.get("color"),
            description: r.get("description"),
            geometry_json: r.get("geometry_json"),
        })
        .collect();

    // 3. Parcours
    let parcours_rows = sqlx::query(
        "SELECT id, name, color, start_time, speed_low, speed_high, geometry_json FROM parcours WHERE event_id = ?",
    )
    .bind(&event_id)
    .fetch_all(&pool)
    .await
    .map_err(|e| e.to_string())?;

    let parcours: Vec<ParcoursData> = parcours_rows
        .into_iter()
        .map(|r| ParcoursData {
            id: r.get("id"),
            name: r.get("name"),
            color: r.get("color"),
            start_time: r.get("start_time"),
            speed_low: r.get("speed_low"),
            speed_high: r.get("speed_high"),
            geometry_json: r.get("geometry_json"),
        })
        .collect();

    // 4. Points (avec photos et obstacles)
    let point_rows = sqlx::query(
        "SELECT id, x, y, name, comment, type, status FROM point WHERE event_id = ?",
    )
    .bind(&event_id)
    .fetch_all(&pool)
    .await
    .map_err(|e| e.to_string())?;

    let mut points: Vec<PointData> = Vec::new();
    for pr in point_rows {
        let point_id: String = pr.get("id");

        let pic_rows = sqlx::query(
            "SELECT id, image_data FROM picture WHERE point_id = ?",
        )
        .bind(&point_id)
        .fetch_all(&pool)
        .await
        .map_err(|e| e.to_string())?;

        let pictures: Vec<PictureData> = pic_rows
            .into_iter()
            .map(|r| PictureData {
                id: r.get("id"),
                image: r.get("image_data"),
            })
            .collect();

        let obs_rows = sqlx::query(
            "SELECT id, type_id, number, name, description, width, length FROM obstacle WHERE point_id = ?",
        )
        .bind(&point_id)
        .fetch_all(&pool)
        .await
        .map_err(|e| e.to_string())?;

        let obstacles: Vec<ObstacleData> = obs_rows
            .into_iter()
            .map(|r| ObstacleData {
                id: r.get("id"),
                type_id: r.get("type_id"),
                number: r.get("number"),
                name: r.get("name"),
                description: r.get("description"),
                width: r.get("width"),
                length: r.get("length"),
            })
            .collect();

        points.push(PointData {
            id: point_id,
            x: pr.get("x"),
            y: pr.get("y"),
            name: pr.get("name"),
            comment: pr.get("comment"),
            r#type: pr.get("type"),
            status: pr.get("status"),
            pictures,
            obstacles,
        });
    }

    // 5. Points d'intérêt
    let interest_rows = sqlx::query(
        "SELECT id, x, y, description FROM interest WHERE event_id = ?",
    )
    .bind(&event_id)
    .fetch_all(&pool)
    .await
    .map_err(|e| e.to_string())?;

    let interests: Vec<InterestData> = interest_rows
        .into_iter()
        .map(|r| InterestData {
            id: r.get("id"),
            x: r.get("x"),
            y: r.get("y"),
            description: r.get("description"),
        })
        .collect();

    // 6. Équipements (avec coordonnées)
    let equip_rows = sqlx::query(
        "SELECT id, type_id, quantity, length_per_unit, description, date_pose, date_depose FROM equipement WHERE event_id = ?",
    )
    .bind(&event_id)
    .fetch_all(&pool)
    .await
    .map_err(|e| e.to_string())?;

    let mut equipements: Vec<EquipementData> = Vec::new();
    for er in equip_rows {
        let equip_id: String = er.get("id");

        let coord_rows = sqlx::query(
            "SELECT x, y, order_index FROM equipement_coordinate WHERE equipement_id = ? ORDER BY order_index",
        )
        .bind(&equip_id)
        .fetch_all(&pool)
        .await
        .map_err(|e| e.to_string())?;

        let coordinates: Vec<CoordinateData> = coord_rows
            .into_iter()
            .map(|r| CoordinateData {
                x: r.get("x"),
                y: r.get("y"),
                order_index: r.get("order_index"),
            })
            .collect();

        equipements.push(EquipementData {
            id: equip_id,
            type_id: er.get("type_id"),
            quantity: er.get("quantity"),
            length_per_unit: er.get("length_per_unit"),
            description: er.get("description"),
            date_pose: er.get("date_pose"),
            date_depose: er.get("date_depose"),
            coordinates,
        });
    }

    // 7. Équipes (avec membres)
    let team_rows = sqlx::query("SELECT id, name FROM team WHERE event_id = ?")
        .bind(&event_id)
        .fetch_all(&pool)
        .await
        .map_err(|e| e.to_string())?;

    let mut teams: Vec<TeamData> = Vec::new();
    for tr in team_rows {
        let team_id: String = tr.get("id");

        let member_rows = sqlx::query(
            "SELECT p.id, p.firstname, p.lastname, p.email, p.phone_number
             FROM person p JOIN member m ON m.person_id = p.id
             WHERE m.team_id = ?",
        )
        .bind(&team_id)
        .fetch_all(&pool)
        .await
        .map_err(|e| e.to_string())?;

        let members: Vec<PersonData> = member_rows
            .into_iter()
            .map(|r| PersonData {
                id: r.get("id"),
                firstname: r.get("firstname"),
                lastname: r.get("lastname"),
                email: r.get("email"),
                phone_number: r.get("phone_number"),
            })
            .collect();

        teams.push(TeamData {
            id: team_id,
            name: tr.get("name"),
            members,
        });
    }

    // 8. Types d'équipement (données de référence)
    let type_rows = sqlx::query("SELECT id, name, description FROM type")
        .fetch_all(&pool)
        .await
        .map_err(|e| e.to_string())?;

    let equipment_types: Vec<TypeData> = type_rows
        .into_iter()
        .map(|r| TypeData {
            id: r.get("id"),
            name: r.get("name"),
            description: r.get("description"),
        })
        .collect();

    // 9. Types d'obstacle (données de référence)
    let obs_type_rows = sqlx::query(
        "SELECT id, name, description, width, length FROM obstacle_type",
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| e.to_string())?;

    let obstacle_types: Vec<ObstacleTypeData> = obs_type_rows
        .into_iter()
        .map(|r| ObstacleTypeData {
            id: r.get("id"),
            name: r.get("name"),
            description: r.get("description"),
            width: r.get("width"),
            length: r.get("length"),
        })
        .collect();

    // Construire l'export
    let event_name_for_file = event.name.clone().unwrap_or_else(|| "evenement".to_string());

    let export = EventExport {
        version: "1.0.0".to_string(),
        event,
        zones,
        parcours,
        points,
        interests,
        equipements,
        teams,
        equipment_types,
        obstacle_types,
    };

    let json = serde_json::to_string_pretty(&export).map_err(|e| e.to_string())?;

    // Boîte de dialogue de sauvegarde
    let safe_name = event_name_for_file
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect::<String>();
    let default_filename = format!("{}.json", safe_name);

    let (dir_path, _) = utils::create_file_name("export".to_string(), "json".to_string());

    let dialog = FileDialog::new()
        .set_title("Exporter l'événement en JSON")
        .set_file_name(&default_filename)
        .set_directory(&dir_path)
        .add_filter("JSON (.json)", &["json"])
        .add_filter("Any", &["*"]);

    if let Some(file_path) = dialog.save_file() {
        std::fs::write(&file_path, &json).map_err(|e| e.to_string())?;
        println!("✅ Export JSON sauvegardé : {}", file_path.display());
        Ok(file_path.display().to_string())
    } else {
        Err("Export annulé par l'utilisateur".to_string())
    }
}

// ============================================
// IMPORT JSON
// ============================================

#[tauri::command]
pub async fn import_event_json(app: AppHandle) -> Result<String, String> {
    // 1. Boîte de dialogue d'ouverture
    let dialog = FileDialog::new()
        .set_title("Importer un événement depuis un fichier JSON")
        .add_filter("JSON (.json)", &["json"])
        .add_filter("Any", &["*"]);

    let file_path = dialog
        .pick_file()
        .ok_or_else(|| "Import annulé par l'utilisateur".to_string())?;

    // 2. Lire et parser le fichier
    let content = std::fs::read_to_string(&file_path).map_err(|e| {
        format!("Impossible de lire le fichier : {}", e)
    })?;

    let export: EventExport = serde_json::from_str(&content).map_err(|e| {
        format!("Format JSON invalide : {}", e)
    })?;

    println!(
        "📥 Import JSON : événement '{}' avec {} points, {} équipements",
        export.event.name.as_deref().unwrap_or("?"),
        export.points.len(),
        export.equipements.len()
    );

    let pool = db::get_db_pool(&app).await?;

    // 3. Créer l'événement avec un nouvel ID
    let new_event_id = Uuid::new_v4().to_string();
    let event_name = export.event.name.as_deref().unwrap_or("Import");
    let import_name = format!("{} (importé)", event_name);

    sqlx::query("INSERT INTO event (id, name, start_date, end_date) VALUES (?, ?, ?, ?)")
        .bind(&new_event_id)
        .bind(&import_name)
        .bind(&export.event.start_date)
        .bind(&export.event.end_date)
        .execute(&pool)
        .await
        .map_err(|e| format!("Erreur création événement : {}", e))?;

    // 4. Insérer les types d'équipement (INSERT OR IGNORE pour ne pas dupliquer)
    for t in &export.equipment_types {
        sqlx::query(
            "INSERT OR IGNORE INTO type (id, name, description) VALUES (?, ?, ?)",
        )
        .bind(&t.id)
        .bind(&t.name)
        .bind(&t.description)
        .execute(&pool)
        .await
        .map_err(|e| format!("Erreur type équipement : {}", e))?;
    }

    // 5. Insérer les types d'obstacle (INSERT OR IGNORE)
    for ot in &export.obstacle_types {
        sqlx::query(
            "INSERT OR IGNORE INTO obstacle_type (id, name, description, width, length) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&ot.id)
        .bind(&ot.name)
        .bind(&ot.description)
        .bind(ot.width)
        .bind(ot.length)
        .execute(&pool)
        .await
        .map_err(|e| format!("Erreur type obstacle : {}", e))?;
    }

    // 6. Insérer les zones
    for z in &export.zones {
        let new_id = Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO zone (id, event_id, name, color, description, geometry_json) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&new_id)
        .bind(&new_event_id)
        .bind(&z.name)
        .bind(&z.color)
        .bind(&z.description)
        .bind(&z.geometry_json)
        .execute(&pool)
        .await
        .map_err(|e| format!("Erreur zone : {}", e))?;
    }

    // 7. Insérer les parcours
    for p in &export.parcours {
        let new_id = Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO parcours (id, event_id, name, color, start_time, speed_low, speed_high, geometry_json) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&new_id)
        .bind(&new_event_id)
        .bind(&p.name)
        .bind(&p.color)
        .bind(p.start_time)
        .bind(p.speed_low)
        .bind(p.speed_high)
        .bind(&p.geometry_json)
        .execute(&pool)
        .await
        .map_err(|e| format!("Erreur parcours : {}", e))?;
    }

    // 8. Insérer les points (avec photos et obstacles)
    for pt in &export.points {
        let new_point_id = Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO point (id, event_id, x, y, name, comment, type, status) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&new_point_id)
        .bind(&new_event_id)
        .bind(pt.x)
        .bind(pt.y)
        .bind(&pt.name)
        .bind(&pt.comment)
        .bind(&pt.r#type)
        .bind(pt.status)
        .execute(&pool)
        .await
        .map_err(|e| format!("Erreur point : {}", e))?;

        // Photos
        for pic in &pt.pictures {
            sqlx::query(
                "INSERT INTO picture (point_id, image_data) VALUES (?, ?)",
            )
            .bind(&new_point_id)
            .bind(&pic.image)
            .execute(&pool)
            .await
            .map_err(|e| format!("Erreur picture : {}", e))?;
        }

        // Obstacles
        for obs in &pt.obstacles {
            let new_obs_id = Uuid::new_v4().to_string();
            sqlx::query(
                "INSERT INTO obstacle (id, point_id, type_id, number, name, description, width, length) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&new_obs_id)
            .bind(&new_point_id)
            .bind(&obs.type_id)
            .bind(obs.number)
            .bind(&obs.name)
            .bind(&obs.description)
            .bind(obs.width)
            .bind(obs.length)
            .execute(&pool)
            .await
            .map_err(|e| format!("Erreur obstacle : {}", e))?;
        }
    }

    // 9. Insérer les points d'intérêt
    for i in &export.interests {
        let new_id = Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO interest (id, event_id, x, y, description) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&new_id)
        .bind(&new_event_id)
        .bind(i.x)
        .bind(i.y)
        .bind(&i.description)
        .execute(&pool)
        .await
        .map_err(|e| format!("Erreur intérêt : {}", e))?;
    }

    // 10. Insérer les équipements (avec coordonnées)
    for eq in &export.equipements {
        let new_equip_id = Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO equipement (id, event_id, type_id, quantity, length_per_unit, description, date_pose, date_depose) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&new_equip_id)
        .bind(&new_event_id)
        .bind(&eq.type_id)
        .bind(eq.quantity)
        .bind(eq.length_per_unit)
        .bind(&eq.description)
        .bind(&eq.date_pose)
        .bind(&eq.date_depose)
        .execute(&pool)
        .await
        .map_err(|e| format!("Erreur équipement : {}", e))?;

        for (idx, coord) in eq.coordinates.iter().enumerate() {
            let coord_id = Uuid::new_v4().to_string();
            sqlx::query(
                "INSERT INTO equipement_coordinate (id, equipement_id, x, y, order_index) VALUES (?, ?, ?, ?, ?)",
            )
            .bind(&coord_id)
            .bind(&new_equip_id)
            .bind(coord.x)
            .bind(coord.y)
            .bind(idx as i64)
            .execute(&pool)
            .await
            .map_err(|e| format!("Erreur coordonnée : {}", e))?;
        }
    }

    // 11. Insérer les équipes (avec membres)
    for team in &export.teams {
        let new_team_id = Uuid::new_v4().to_string();
        sqlx::query("INSERT INTO team (id, event_id, name) VALUES (?, ?, ?)")
            .bind(&new_team_id)
            .bind(&new_event_id)
            .bind(&team.name)
            .execute(&pool)
            .await
            .map_err(|e| format!("Erreur équipe : {}", e))?;

        for member in &team.members {
            // Insérer la personne (INSERT OR IGNORE si elle existe déjà)
            sqlx::query(
                "INSERT OR IGNORE INTO person (id, firstname, lastname, email, phone_number) VALUES (?, ?, ?, ?, ?)",
            )
            .bind(&member.id)
            .bind(&member.firstname)
            .bind(&member.lastname)
            .bind(&member.email)
            .bind(&member.phone_number)
            .execute(&pool)
            .await
            .map_err(|e| format!("Erreur personne : {}", e))?;

            // Lier le membre à l'équipe
            let member_id = Uuid::new_v4().to_string();
            sqlx::query(
                "INSERT OR IGNORE INTO member (id, team_id, person_id) VALUES (?, ?, ?)",
            )
            .bind(&member_id)
            .bind(&new_team_id)
            .bind(&member.id)
            .execute(&pool)
            .await
            .map_err(|e| format!("Erreur membre : {}", e))?;
        }
    }

    println!("✅ Import JSON terminé : événement '{}'", import_name);
    Ok(new_event_id)
}
