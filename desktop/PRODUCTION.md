# Production locale • alpha 17

Le moteur Rust de desktop/src-tauri/src est partagé par les commandes MCP et l’application. Les sept outils restent internes. Aucun service supplémentaire à installer. Les profils, le plugin Sync V2 et la mise à jour restent dans leur circuit habituel.

## Essayer un lot dans un projet vierge

Appeler produce_scene avec {"scene":"rescue"} pour examiner le plan. Pour créer uniquement le premier élément, utiliser {"scene":"rescue","execute":true,"step":1,"profile":"balanced"}. Omettre step pour exécuter toutes les étapes. Chaque appel écrit de nouveaux fichiers dans .vibeforge/assets. Après une erreur, reprendre avec le numéro de l’étape indiqué. Les étapes déjà réussies restent sur disque.

Les scènes miami, hospital, h145, coast et hud créent respectivement un commissariat, un hôpital, un hélicoptère, un quartier côtier et une interface. rescue et cinematic génèrent des ensembles séparés à mettre en scène. Ces commandes ne produisent pas de montage vidéo ni de jeu publié.

## Capacités et limites à contrôler

- 3D • assemblages paramétriques, profils, lofts, biseaux, pivots, UV et matériaux intégrés. Inspecter le GLB sur trois vues. Les ouvertures sont paramétriques. Pas de retopologie générale ni de booléens arbitraires. Vérifier les collisions à échelle d’avatar.
- Terrain • relief déterministe, eau, routes et structures en maillage. seed règle le relief. Vérifier les raccords et la circulation. Le GLB conserve sa géométrie, sans conversion en voxels Studio.
- 2D • hiérarchie, styles, contrôles et affichage conditionnel. Vérifier le texte, la navigation et les petits écrans.
- Animation • poses R15 ou R6 et marqueurs. Le mannequin local sert à examiner l’interpolation. Contrôler les appuis et les proportions dans Studio.
- VFX • émetteurs multicouches, courbes et dispersion. Le canevas local projette les particules en 2D. Contrôler les collisions visuelles dans Studio.
- SFX et musique • synthèse locale, mixage, WAV et partition MIDI de la recette score. Vérifier la dynamique et le raccord des boucles à l’écoute.

lite réduit les détails, balanced et ultra activent les textures et le son HD. Le profil est choisi par l’agent. export=true fournit aussi glTF et OBJ pour les maillages. Le GLB conserve mieux l’animation et les matériaux. Les checks renseignent les fichiers et leurs limites numériques, jamais les FPS en jeu.

## Validation

Exécuter npm test, npm run build et cargo test --locked --release --manifest-path src-tauri/Cargo.toml. Le test des lots génère les sept scènes dans un répertoire temporaire. Vérifier ensuite studio_status et scene_context. Utiliser insert_asset pour les formats compatibles, importer GLB et WAV séparément avec les permissions du créateur, puis vérifier Output, collisions, avatar, éclairage et son pendant un Playtest. Ne pas publier sans accord.
