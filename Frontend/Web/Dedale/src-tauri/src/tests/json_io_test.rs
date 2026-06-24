#[cfg(test)]
mod tests {
    use crate::json_io::*;

    // ============== Helpers ==============

    fn make_event_export() -> EventExport {
        EventExport {
            version: "1.0.0".to_string(),
            event: EventData {
                id: "evt-1".to_string(),
                name: Some("Test Event".to_string()),
                start_date: Some("2025-06-01".to_string()),
                end_date: Some("2025-06-15".to_string()),
            },
            zones: vec![ZoneData {
                id: "z-1".to_string(),
                name: Some("Zone A".to_string()),
                color: Some("#FF0000".to_string()),
                description: Some("Zone principale".to_string()),
                geometry_json: Some(r#"{"type":"Polygon","coordinates":[]}"#.to_string()),
            }],
            parcours: vec![ParcoursData {
                id: "par-1".to_string(),
                name: Some("Parcours 1".to_string()),
                color: Some("#00FF00".to_string()),
                start_time: Some(1700000000),
                speed_low: Some(3.0),
                speed_high: Some(5.0),
                geometry_json: Some(r#"{"type":"LineString","coordinates":[]}"#.to_string()),
            }],
            points: vec![PointData {
                id: "pt-1".to_string(),
                x: 2.3522,
                y: 48.8566,
                name: Some("Point Sécurité".to_string()),
                comment: Some("Vérifier".to_string()),
                r#type: Some("securite".to_string()),
                status: Some(true),
                pictures: vec![],
                obstacles: vec![ObstacleData {
                    id: "obs-1".to_string(),
                    type_id: "ot-1".to_string(),
                    number: Some(3),
                    name: Some("Arbre".to_string()),
                    description: Some("Grand arbre".to_string()),
                    width: Some(1.5),
                    length: Some(2.0),
                }],
            }],
            interests: vec![InterestData {
                id: "int-1".to_string(),
                x: 2.35,
                y: 48.85,
                description: Some("Point d'intérêt".to_string()),
            }],
            equipements: vec![EquipementData {
                id: "eq-1".to_string(),
                type_id: "type-1".to_string(),
                quantity: Some(5),
                length_per_unit: Some(10),
                description: Some("Barrière test".to_string()),
                date_pose: Some("2025-06-01".to_string()),
                date_depose: Some("2025-06-15".to_string()),
                coordinates: vec![
                    CoordinateData { x: 2.352, y: 48.856, order_index: Some(0) },
                    CoordinateData { x: 2.353, y: 48.857, order_index: Some(1) },
                ],
            }],
            teams: vec![TeamData {
                id: "team-1".to_string(),
                name: Some("Équipe Alpha".to_string()),
                members: vec![PersonData {
                    id: "pers-1".to_string(),
                    firstname: Some("Jean".to_string()),
                    lastname: Some("Dupont".to_string()),
                    email: Some("jean@test.com".to_string()),
                    phone_number: Some("0612345678".to_string()),
                }],
            }],
            equipment_types: vec![TypeData {
                id: "type-1".to_string(),
                name: Some("Barrière".to_string()),
                description: Some("Barrière de sécurité".to_string()),
            }],
            obstacle_types: vec![ObstacleTypeData {
                id: "ot-1".to_string(),
                name: Some("Arbre".to_string()),
                description: Some("Arbre sur le parcours".to_string()),
                width: Some(1.0),
                length: Some(1.0),
            }],
        }
    }

    // ============== Tests de sérialisation ==============

    #[test]
    fn test_serialize_event_export() {
        let export = make_event_export();
        let json = serde_json::to_string_pretty(&export).unwrap();
        assert!(json.contains("\"version\": \"1.0.0\""));
        assert!(json.contains("Test Event"));
        assert!(json.contains("Point Sécurité"));
        assert!(json.contains("Barrière"));
    }

    #[test]
    fn test_deserialize_event_export() {
        let export = make_event_export();
        let json = serde_json::to_string(&export).unwrap();
        let parsed: EventExport = serde_json::from_str(&json).unwrap();

        assert_eq!(parsed.version, "1.0.0");
        assert_eq!(parsed.event.name.as_deref(), Some("Test Event"));
        assert_eq!(parsed.zones.len(), 1);
        assert_eq!(parsed.parcours.len(), 1);
        assert_eq!(parsed.points.len(), 1);
        assert_eq!(parsed.interests.len(), 1);
        assert_eq!(parsed.equipements.len(), 1);
        assert_eq!(parsed.teams.len(), 1);
    }

    #[test]
    fn test_roundtrip_json() {
        let export = make_event_export();
        let json = serde_json::to_string(&export).unwrap();
        let parsed: EventExport = serde_json::from_str(&json).unwrap();
        let json2 = serde_json::to_string(&parsed).unwrap();
        assert_eq!(json, json2);
    }

    // ============== Tests des structures individuelles ==============

    #[test]
    fn test_point_data_with_obstacles() {
        let point = PointData {
            id: "p1".to_string(),
            x: 2.35,
            y: 48.85,
            name: Some("Test".to_string()),
            comment: None,
            r#type: None,
            status: Some(false),
            pictures: vec![PictureData { id: 1, image: Some("base64...".to_string()) }],
            obstacles: vec![
                ObstacleData {
                    id: "o1".to_string(),
                    type_id: "t1".to_string(),
                    number: Some(2),
                    name: Some("Rocher".to_string()),
                    description: None,
                    width: Some(0.5),
                    length: Some(0.8),
                },
            ],
        };

        let json = serde_json::to_string(&point).unwrap();
        assert!(json.contains("Rocher"));
        assert!(json.contains("base64..."));
    }

    #[test]
    fn test_equipement_data_with_coordinates() {
        let eq = EquipementData {
            id: "eq-1".to_string(),
            type_id: "t1".to_string(),
            quantity: Some(10),
            length_per_unit: Some(5),
            description: None,
            date_pose: Some("2025-01-01".to_string()),
            date_depose: None,
            coordinates: vec![
                CoordinateData { x: 1.0, y: 2.0, order_index: Some(0) },
                CoordinateData { x: 3.0, y: 4.0, order_index: Some(1) },
                CoordinateData { x: 5.0, y: 6.0, order_index: Some(2) },
            ],
        };

        assert_eq!(eq.coordinates.len(), 3);
        let json = serde_json::to_string(&eq).unwrap();
        let parsed: EquipementData = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.coordinates.len(), 3);
        assert_eq!(parsed.quantity, Some(10));
    }

    #[test]
    fn test_team_data_with_members() {
        let team = TeamData {
            id: "t1".to_string(),
            name: Some("Alpha".to_string()),
            members: vec![
                PersonData {
                    id: "p1".to_string(),
                    firstname: Some("Alice".to_string()),
                    lastname: Some("Martin".to_string()),
                    email: Some("alice@test.fr".to_string()),
                    phone_number: None,
                },
                PersonData {
                    id: "p2".to_string(),
                    firstname: Some("Bob".to_string()),
                    lastname: Some("Durand".to_string()),
                    email: None,
                    phone_number: Some("0600000000".to_string()),
                },
            ],
        };

        assert_eq!(team.members.len(), 2);
        let json = serde_json::to_string(&team).unwrap();
        assert!(json.contains("Alice"));
        assert!(json.contains("Bob"));
    }

    // ============== Tests de cas limites ==============

    #[test]
    fn test_empty_event_export() {
        let export = EventExport {
            version: "1.0.0".to_string(),
            event: EventData {
                id: "empty".to_string(),
                name: Some("Vide".to_string()),
                start_date: None,
                end_date: None,
            },
            zones: vec![],
            parcours: vec![],
            points: vec![],
            interests: vec![],
            equipements: vec![],
            teams: vec![],
            equipment_types: vec![],
            obstacle_types: vec![],
        };

        let json = serde_json::to_string(&export).unwrap();
        let parsed: EventExport = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.points.len(), 0);
        assert_eq!(parsed.equipements.len(), 0);
        assert_eq!(parsed.teams.len(), 0);
    }

    #[test]
    fn test_deserialize_from_external_json() {
        // Simule un fichier JSON externe (comme un import réel)
        let json = r#"{
            "version": "1.0.0",
            "event": {
                "id": "abc-123",
                "name": "Mon événement",
                "start_date": "2025-07-01",
                "end_date": "2025-07-02"
            },
            "zones": [],
            "parcours": [],
            "points": [{
                "id": "p1",
                "x": 2.35,
                "y": 48.86,
                "name": "Point 1",
                "comment": null,
                "type": "securite",
                "status": true,
                "pictures": [],
                "obstacles": []
            }],
            "interests": [],
            "equipements": [{
                "id": "eq1",
                "type_id": "t1",
                "quantity": 3,
                "length_per_unit": 5,
                "description": "Test",
                "date_pose": "2025-07-01",
                "date_depose": null,
                "coordinates": [{"x": 2.0, "y": 48.0, "order_index": 0}]
            }],
            "teams": [],
            "equipment_types": [{"id": "t1", "name": "Barrière", "description": null}],
            "obstacle_types": []
        }"#;

        let parsed: EventExport = serde_json::from_str(json).unwrap();
        assert_eq!(parsed.event.name.as_deref(), Some("Mon événement"));
        assert_eq!(parsed.points.len(), 1);
        assert_eq!(parsed.equipements.len(), 1);
        assert_eq!(parsed.equipements[0].coordinates.len(), 1);
    }

    #[test]
    fn test_version_field() {
        let export = make_event_export();
        assert_eq!(export.version, "1.0.0");
    }
}
