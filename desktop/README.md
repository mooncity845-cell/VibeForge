# VibeForge 2 · alpha 5 pour Windows x64

VibeForge rassemble des terminaux interactifs, sept générateurs paramétriques et une liaison facultative avec Roblox Studio. L’application utilise Tauri et le composant WebView2 de Windows. Elle n’embarque ni Chromium, ni les assistants, ni leurs modèles.

## Alpha 5 · Versions, équipe et sauvegarde en ligne

Après ouverture du projet, **Versions → Enregistrer** crée une version locale sans ajouter de fichier au jeu. Les fichiers identiques ne sont conservés qu’une fois par historique. La liste présente les 100 versions les plus récentes. **Comparer** indique les fichiers différents. **Restaurer une copie** vérifie les empreintes SHA-256 et écrit une nouvelle arborescence dans le dossier parent que tu choisis. Ouvre-la via **Ouvrir un dossier**. L’original reste intact.

Pour travailler à plusieurs, crée un dossier OneDrive synchronisé sur ton PC et réservé à un seul jeu, séparé du dossier de travail. Partage-le avec les membres de confiance qui doivent y écrire. Chaque membre ouvre sa propre copie de travail, choisit **Versions → Sauvegarde et équipe**, saisit un nom distinct et sélectionne sa copie synchronisée du même dossier partagé. Enregistre une version, attends la fin de la synchronisation du fournisseur, puis actualise l’historique sur l’autre PC. Compare et restaure les contributions dans des copies distinctes. Pas de fusion simultanée. Le fournisseur du dossier gère l’accès, les quotas et le transfert. Le succès local ne prouve pas l’arrivée en ligne.

La sauvegarde automatique est facultative et concerne le projet actif toutes les 28 secondes environ pendant que l’application est ouverte. Elle conserve Lua, Luau, TS, TSX, project.json, modèles et places Roblox, GLB, PNG, JPG, JPEG, WAV et les créations compatibles. Limites de 24 Mio par fichier, 256 Mio et 4 000 fichiers par version. Les dossiers cachés sauf les créations VibeForge, les dépendances usuelles, les liens symboliques et certains noms sensibles sont exclus. Les fichiers peuvent contenir des secrets en clair. Vérifie le contenu avant de partager. Ne place jamais un historique partagé dans le dossier de travail.

## Code et Studio

Après connexion du plugin et activation des modifications, ouvre **Versions → Suivre les fichiers**. Les scripts Lua et Luau existants et modifiés sont détectés, stabilisés et compilés localement sans être exécutés. Un accord est requis pour chaque fichier envoyé. Le suivi s’arrête en cas de refus, d’erreur ou de changement de scène. Relance-le après correction. La suppression d’un fichier local conserve sa copie Studio. Les modifications faites dans Studio ne reviennent pas sur disque. Un conflit bloque le remplacement. Maximum de 100 000 octets par script et 4 Mo de sources.

Les fichiers *.server.luau rejoignent ServerScriptService, *.client.luau rejoignent StarterPlayerScripts et les autres deviennent des ModuleScript dans ReplicatedStorage. Les suffixes .lua fonctionnent aussi. Chaque destination dispose de son dossier VibeForge. Les scripts synchronisés pourront s’exécuter pendant la prochaine partie. Relis le code avant confirmation et utilise une place de test. Garde toute logique confidentielle côté serveur. Les brouillons créés avec create_script restent désactivés.

Active le serveur de VibeForge et le MCP officiel de Studio pour utiliser studio_native. Demande à l’agent de découvrir les outils avec discover et d’identifier la fenêtre via list_roblox_studios. Les opérations prises en charge dépendent de la version de Studio. VibeForge relaie sur confirmation les recherches, lectures de scripts, captures, consoles, commandes de test, entrées utilisateur et certaines générations. Les résultats peuvent aller au fournisseur de ton agent. Certaines générations peuvent consommer du quota. L’outil ne donne ni accès générique à Open Cloud ni exécution libre de Luau. Vérifie les permissions dans Studio. [Outils officiels](https://create.roblox.com/docs/studio/mcp).

## Dictée locale

Dans un terminal, clique sur le micro ou presse **Ctrl + Espace**. Le pack vocal facultatif télécharge environ 82 Mo au premier usage. L’app vérifie les empreintes du [moteur whisper.cpp 1.8.2](https://github.com/ggml-org/whisper.cpp/releases/tag/v1.8.2) et du [modèle Tiny multilingue](https://huggingface.co/ggerganov/whisper.cpp/blob/main/ggml-tiny.bin). Choisis une des 25 langues, autorise le microphone, dicte 60 secondes au maximum puis relis la transcription. La précision dépend de la langue, du bruit et du modèle. La transcription est locale, les fichiers temporaires sont retirés après traitement. **Insérer sans envoyer** colle une seule ligne dans le terminal. Windows + H reste une solution de repli dans la zone de texte. Pour libérer l’espace du pack, ferme VibeForge puis retire uniquement %LOCALAPPDATA%/VibeForge2/voice-182.

## Outils créatifs réservés aux agents

- 3D et terrain. Les grands GLB sont découpés sans simplification avec un maximum de 20 000 triangles par maillage. Le budget est revérifié pour les envois GLB. Les tubes suivent un chemin de points 3D. Des corridors avec hauteur et bord progressif permettent de creuser un chenal ou d’aplanir un terrain.
- Interface et animation. Les boutons peuvent basculer la visibilité d’un calque. L’animation accepte la symétrie, les rotations par le chemin court et des marqueurs de synchronisation. Lecture à vitesse normale, 0,25 ou 0,1.
- Effets. Les couches acceptent délai, rafale, rotation, étirement et flash. La prévisualisation des rafales se répète. Dans Studio, le déclenchement initial ne crée pas de logique de jeu récurrente.
- Sons et musique. Les couches et notes personnalisées proposent stéréo, panoramique, réverbération, 44,1 kHz, corde pincée, synthèse FM et cuivres. Voir [les paramètres](src-tauri/src/tools.json).

## Compte Roblox et confirmations

L’accueil commence vide. L’ancien historique reste local, sans réimport automatique. Utilise **Ouvrir un dossier** pour retrouver un projet existant. **Nouveau projet** crée uniquement un dossier vide. La consultation de la bibliothèque ne crée aucun fichier. Les générateurs écrivent dans `.vibeforge/assets` uniquement lorsque tu les utilises. Les boutons « … » permettent de choisir une illustration locale, d’épingler un projet ou de le retirer de l’historique.

**Profil Studio** — Dans VibeForge, choisis **Connexion → Associer via Studio**. Après mise à jour, relance Roblox Studio et ouvre **Plugins → Sync V2 → Associer mon profil**. Le plugin communique l’identifiant du compte Studio sur le port local 49174 pendant la demande. Le profil utilise les données publiques de Roblox. Cette association ne confère aucun droit Open Cloud.

**Accès du compte** — Le propriétaire de VibeForge doit [enregistrer une application OAuth Roblox](https://create.roblox.com/docs/cloud/auth/oauth2-registration) pour les clients publics avec PKCE. L’intégration par navigateur est prévue pour le test local sous Windows, avec le retour exact `http://localhost:49175/oauth/callback`. Configure `openid`, `profile`, `universe:read`, `asset:read` et `asset:write` dans Roblox. Ajoute le Client ID public à la variable de dépôt GitHub Actions `ROBLOX_CLIENT_ID` avant compilation ou dans **Connexion → Configurer la connexion web**. N’entre jamais de secret, cookie ou mot de passe dans VibeForge. Vérifie le nom de l’application et les ressources choisies sur Roblox. La diffusion au public dépend de l’approbation Roblox et des URL de retour autorisées. Le profil Studio reste disponible sans enregistrement.

Dans **Connexion**, sélectionne uniquement les accès voulus. Le jeton d’accès reste en mémoire dans le processus de bureau. Il faut se reconnecter à expiration ou après fermeture. **Déconnecter** oublie l’accès local. Pour révoquer le consentement chez Roblox, utilise les paramètres du compte Roblox. Arrête aussi le serveur pour couper l’accès à Studio.

**Actions des agents** — Active le serveur local dans VibeForge. Chaque lecture Open Cloud, envoi de fichier et modification de la scène via VibeForge demande une confirmation distincte. Un refus, la touche Échap ou 90 secondes sans réponse annulent la demande. Les lectures locales de la scène restent possibles en lecture seule. Ces protections s’appliquent aux outils VibeForge. Elles ne contrôlent pas les actions indépendantes d’un CLI exécuté avec ses propres identifiants.

- `roblox_read` consulte les métadonnées d’une expérience ou d’une création autorisée par son identifiant, ou vérifie une opération d’import. Indique `kind` parmi `universe`, `asset` et `operation`, puis `id` sous forme de chaîne.
- `roblox_upload` crée un fichier sur le compte personnel connecté. Fournis un nom et un chemin relatif au projet, par exemple `models/garage.glb`. Cette version accepte les fichiers GLB, PNG, JPEG et WAV, jusqu’à 20 Mo. La demande affiche le destinataire et le chemin complet. Le fichier envoyé est celui lu avant confirmation. [Roblox traite ensuite l’import](https://create.roblox.com/docs/cloud/guides/usage-assets) et peut le refuser. Vérifie le statut de l’opération avant toute nouvelle tentative.
- Aucune mise en ligne automatique du jeu, suppression ou modification d’un asset existant. Les modèles et sons importés doivent encore être placés dans la scène.


## Démarrer

1. Dans [Actions → VibeForge 2 • Windows](https://github.com/mooncity845-cell/VibeForge/actions/workflows/v2.yml?query=branch%3Av2), ouvre une compilation réussie de la branche `v2`. Connecte-toi à GitHub pour télécharger l’archive **VibeForge-2-Windows-x64**. Les archives sont conservées 30 jours.
2. Extrais le ZIP. Vérifie la provenance de l’installateur avant de lancer le fichier `x64-setup.exe`. Cette alpha est non signée. Tu peux comparer le résultat de `Get-FileHash .\VibeForge_2.0.0-alpha.5_x64-setup.exe` avec le SHA-256 du journal de compilation. L’installation concerne ton compte Windows. Si WebView2 manque, sa récupération nécessite Internet.
3. Lance VibeForge, consulte le diagnostic et clique sur **Continuer**. Ouvre un dossier existant ou choisis **Nouveau projet** pour créer un dossier local vide. Le premier lancement installe le plugin local. Pour générer des fichiers avec un agent, tu peux choisir un dossier vide et laisser le serveur éteint.
4. Si tu as déjà un CLI installé, choisis **Ajouter un agent**. Connecte-toi dans le terminal de ce fournisseur si nécessaire. Les comptes, quotas et conditions restent ceux du fournisseur. VibeForge ne demande aucune clé API. La présence d’un exécutable ne confirme ni la connexion ni les droits de ton compte.

## Accueil et diagnostic

Les onglets gardent les sessions ouvertes pendant la navigation. La croix sur une carte retire le projet de l’historique sans supprimer son dossier. Ferme ses terminaux avant de le retirer. Les cartes indiquent les sessions locales, sans supposer de correspondance avec une place Roblox.

Le diagnostic distingue la présence de Studio, son processus, le plugin et la réponse du serveur MCP. Si Studio est ouvert, VibeForge recherche StudioMCP.exe dans la dernière installation locale standard de Studio et demande la liste des outils par les flux standard. Le processus de diagnostic est fermé après le test avec un délai de réponse de six secondes. Ce test facultatif ne lance aucune action sur la scène. Les installations personnalisées ou utilisant uniquement un lanceur peuvent ne pas être reconnues. Voir la [documentation Roblox](https://create.roblox.com/docs/fr-fr/studio/mcp). Pour refaire le test, ouvre **Paramètres → Roblox Studio → Diagnostic complet**.

L’étape de connexion du projet vérifie successivement le dossier, le serveur local et la liaison du plugin. **Continuer sans attendre** ouvre les agents même si Studio est fermé. Le serveur reste actif jusqu’à son arrêt manuel ou la fermeture de VibeForge.

## Améliorations de l’alpha 3

Les sept outils acceptent de nouvelles options dans les [exemples testés](tests/recipes.json). Les boîtes peuvent avoir des bords arrondis avec `bevel` et le terrain des normales lissées avec `smoothNormals`. Les éléments 2D acceptent une rotation et un alignement. Les pistes d’animation acceptent l’interpolation cubique monotone. Les particules ont une montée progressive et une opacité maximale. Les sons et les notes acceptent le vibrato et un filtre passe-bas à fréquence variable. Les fichiers restent procéduraux.

## Agents

VibeForge cherche `codex`, `claude`, `opencode`, `grok`, `agy` et `powershell` dans le PATH et plusieurs dossiers utilisateur, avec prise en charge des lanceurs npm de Codex, Claude Code et OpenCode via Node. Redémarre l’application après un changement du PATH.

- **Ctrl + Maj + N** ouvre le choix des agents. Jusqu’à quatre terminaux peuvent rester actifs dans la fenêtre, tous projets confondus. Déplace un en-tête sur un autre pour les échanger. Fais glisser une séparation pour redimensionner les panneaux. Double-clique dessus pour rétablir les proportions.
- **Ctrl + K** recherche un projet ou un agent hors du terminal. **Ctrl + Maj + C** copie la sélection du terminal.
- Le serveur MCP est lancé sur les flux standard par le CLI. Codex et Claude Code reçoivent leur configuration en argument, OpenCode v2 par variable d’environnement. Dans Réglages, **Activer MCP** propose un fichier de projet pour Grok (`.grok/config.toml`) et Antigravity (`.agents/mcp_config.json`). Les configurations existantes sont conservées. Ces fichiers peuvent contenir tes chemins Windows locaux. Vérifie-les avant de partager un projet.
- Pour un client configuré à la main, utilise le chemin de `vibeforge.exe` et les deux arguments `--mcp` et le chemin absolu du projet. Les 22 outils sont décrits dans [tools.json](src-tauri/src/tools.json). Les options et la prise en charge de MCP dépendent de la version du client.

Essaie cette demande dans un agent connecté à MCP.

> Utilise forge_3d pour créer un bâtiment de 3 niveaux, forge_2d pour créer une barre de vie et forge_sfx pour un son de clic. Vérifie avec list_assets et donne-moi les chemins des fichiers. Ne modifie pas Studio.

## Créer et retrouver les fichiers

L’accueil propose de choisir un projet. Ouvre ensuite un terminal dans **Agents**. Les sept moteurs sont uniquement accessibles aux agents via MCP. Les assistants choisissent leurs outils selon ta demande et peuvent te demander de les autoriser. La génération est procédurale, sans modèle neuronal de génération 3D intégré.

**Créations** affiche les fichiers disponibles dans `.vibeforge/assets` avec leurs métadonnées. Actualise la liste après la création par un agent. Le bouton **Fichiers** ouvre ce dossier.

| Création | Résultat et utilisation |
| --- | --- |
| Bâtiment, colonne, arche, sphère, caisse et terrain | GLB avec couleurs par sommet, aperçu 3D orientable et import manuel dans Studio |
| Barre de vie, menu et inventaire | JSON convertible en ScreenGui dans StarterGui. Les boutons peuvent afficher ou cacher un calque ciblé |
| Salut, marche et repos R6/R15 | Poses interpolées sur un mannequin simplifié. Vérifie le brouillon KeyframeSequence sur ton rig avant publication |
| Étincelles, fumée et éclats | Aperçu de particules et insertion d’un ParticleEmitter dans Studio |
| Bruitages et musique | Synthèse WAV mono à 22 050 Hz. Import manuel, avec les autorisations audio Roblox requises |

### Contrôle des moteurs par les agents

Les [exemples testés](tests/recipes.json) donnent les arguments complets de chaque moteur, à utiliser avec les outils `forge_*`. Les anciens préréglages fonctionnent toujours.

- **3D** · assemble jusqu’à 256 définitions de pièces avec transformations, répétitions, profils de révolution ou triangles libres. Les maillages comportent des normales, des UV projetées et des matériaux PBR sans textures photographiques. Budget de 60 000 triangles par assemblage.
- **Terrain** · règle le bruit à six octaves, l’érosion thermique, la hauteur d’eau, la fréquence, la graine et le profil insulaire.
- **2D** · compose des calques en coordonnées normalisées, avec texte, dimensions, couleurs et arrondis.
- **Animation** · donne les courbes de rotation et de déplacement par articulation, interpolation linéaire ou lissée et jusqu’à 50 instants distincts.
- **VFX** · combine jusqu’à six émetteurs avec gradients de couleurs et de tailles, accélération, dispersion et frottement.
- **SFX** · superpose des oscillateurs et du bruit, module fréquence et enveloppe, puis applique filtre et écho.
- **Musique** · programme des notes simultanées, leurs hauteurs MIDI, leur timbre et leur durée en temps, jusqu’à 24 secondes de sortie.

La détection de Studio indique seulement que son processus Windows est ouvert. Seule la liaison avec Sync V2 confirme la connexion à une scène. Le rendu de l’aperçu peut différer de Studio. Les créations s’accumulent dans le dossier du jeu. L’interface liste au plus 500 entrées récentes.

## Connecter Studio

1. Relance Studio après la première ouverture de VibeForge. Clique sur **Roblox Studio** ou sur son indicateur d’état en haut à droite, vérifie l’état du plugin, puis clique sur **Activer le serveur**.
2. Dans Studio, ouvre **Plugins → Sync V2 → Connecter cette scène**. Autorise la requête HTTP locale si Studio la demande. Vérifie la scène avec **Lire la scène**.
3. Le plugin démarre en lecture seule. Pour insérer une interface, une animation ou un effet depuis **Créations**, active les modifications dans le plugin, hors mode Play. Tous les agents ouverts partagent la même scène. Ne donne cet accès qu’à des projets et des agents de confiance. La lecture seule dans Studio ne limite pas l’accès des CLI aux fichiers locaux.
4. Déconnecte le plugin ou arrête le serveur après utilisation. Sa fermeture est automatique à la sortie de VibeForge. Les scripts créés sont des brouillons sans exécution automatique.

Le serveur écoute uniquement sur `127.0.0.1:49173`. Le plugin ne lance aucune requête avant la connexion. Garde privés les fichiers locaux `%LOCALAPPDATA%\Roblox\Plugins\VibeForgeSyncV2.rbxmx` et `%LOCALAPPDATA%\VibeForge2\sync.keys`. Pour retirer le plugin, ferme les deux applications puis supprime uniquement ce fichier rbxmx. Il sera réinstallé au prochain démarrage de VibeForge.

## Développement

Depuis `desktop`, avec Node 24, Rust stable MSVC, les outils C++ Windows et WebView2, lance les commandes suivantes.

```powershell
npm ci
node studio/package.cjs
npm test
cargo test --locked --release --manifest-path src-tauri/Cargo.toml
npm run tauri -- dev
```

Pour compiler après la fermeture de la fenêtre de développement, lance `npm run tauri -- build --bundles nsis -- --locked` puis `node tests/windows.cjs`. La CI contrôle le protocole MCP, les fichiers, le pseudo-terminal Windows et le démarrage de WebView2. Elle ne s’authentifie pas auprès des fournisseurs et ne lance pas Roblox Studio.
