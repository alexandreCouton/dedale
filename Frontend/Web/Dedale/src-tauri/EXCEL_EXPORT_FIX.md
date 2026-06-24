# Modifications Export/Import — Points, Équipements & JSON

## Résumé des changements

### Fix Export Excel (`excel.rs`)

**Problème** : seuls les points étaient exportés, les colonnes obstacles/équipements étaient vides.

**Solution** : l'export produit un fichier à 2 feuilles :
- **"Points"** : ID, Nom, X, Y, Commentaire, Type, Statut, Événement
- **"Équipements"** : ID, Type, Description, Quantité, Longueur, Dates, Coordonnées

La commande retourne le chemin réel choisi par l'utilisateur (corrige la notification).

### Import/Export JSON (`json_io.rs`) — NOUVEAU

Module complet pour sauvegarder/restaurer un événement entier :

**Export** (`export_event_json`) :
- Sérialise un événement complet en JSON (zones, parcours, points + photos + obstacles, intérêts, équipements + coordonnées, équipes + membres, types de référence).
- Boîte de dialogue de sauvegarde avec nom de fichier basé sur le nom de l'événement.

**Import** (`import_event_json`) :
- Ouvre un fichier JSON et crée un nouvel événement `"(importé)"`.
- Génère de nouveaux UUIDs pour toutes les entités (pas de collision d'IDs).
- `INSERT OR IGNORE` sur les types de référence pour éviter les doublons.
- Importe la totalité : zones, parcours, points (photos, obstacles), intérêts, équipements (coordonnées), équipes (personnes, membres).

### Modifications structurelles (`types.rs`)

- `ObstacleWithType` : struct pour lier obstacle + infos type (JOIN).
- `PointWithDetails.obstacles` : vecteur d'obstacles par point.
- `EquipementComplet.quantity` : champ quantité ajouté.

### Frontend (`Data.tsx`)

- Bouton **"Exporter en JSON"** (bleu) : exporte l'événement sélectionné.
- Bouton **"Importer depuis JSON"** (violet) : importe un fichier JSON.
- Notification corrigée : affiche le chemin réel du fichier sauvegardé.
- Suppression des paramètres inutiles dans l'appel Excel.

### Autres fichiers impactés

| Fichier | Raison |
|---------|--------|
| `db/points.rs` | Requête obstacles ajoutée (LEFT JOIN obstacle_type) |
| `db/equipements.rs` | Mapping du champ `quantity` |
| `db/teams.rs` | Ajout `quantity: None` pour compatibilité struct |
| `pdf.rs` | Ajout `obstacles: vec![]` pour compatibilité struct |
| `lib.rs` | Enregistrement module `json_io` + commandes Tauri |

## Format JSON exporté

```json
{
  "version": "1.0.0",
  "event": { "id", "name", "start_date", "end_date" },
  "zones": [{ "id", "name", "color", "description", "geometry_json" }],
  "parcours": [{ "id", "name", "color", "start_time", "speeds", "geometry_json" }],
  "points": [{ "id", "x", "y", "name", "comment", "type", "status", "pictures", "obstacles" }],
  "interests": [{ "id", "x", "y", "description" }],
  "equipements": [{ "id", "type_id", "quantity", "length_per_unit", "dates", "coordinates" }],
  "teams": [{ "id", "name", "members": [{ "id", "firstname", "lastname", "email", "phone" }] }],
  "equipment_types": [{ "id", "name", "description" }],
  "obstacle_types": [{ "id", "name", "description", "width", "length" }]
}
```

## Tests

121 tests passent (`cargo test`) dont :
- 18 tests `excel_test` : structures, sérialisation, fallbacks
- 9 tests `json_io_test` : sérialisation/désérialisation, roundtrip, import simulé, cas limites
