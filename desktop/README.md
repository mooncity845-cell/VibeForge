# VibeForge 2 · alpha 16 pour Windows x64

VibeForge rassemble des terminaux interactifs, sept générateurs paramétriques et une liaison facultative avec Roblox Studio. L’application utilise Tauri et le composant WebView2 de Windows. Elle n’embarque ni Chromium, ni les assistants, ni leurs modèles.

## Mises à jour automatiques

Depuis l’alpha 6 ou une version antérieure, installe une dernière fois [la version Windows du canal v2](https://github.com/mooncity845-cell/VibeForge/releases). Choisis le fichier `x64-setup.exe` de la version `vf-win-` la plus récente. Windows peut afficher SmartScreen car le programme ne dispose pas d’un certificat Authenticode.

L’application consulte GitHub au démarrage puis toutes les trois heures pendant son utilisation. La vérification ne transmet ni contenu de projet ni identifiants Roblox. GitHub reçoit la requête réseau. **Paramètres → Mises à jour** donne accès à l’historique, à la vérification manuelle et à l’option pour désactiver les téléchargements automatiques. Tu peux aussi cliquer sur le numéro de version en bas de la fenêtre.

Quand **Mise à jour prête** apparaît, enregistre ton travail, ferme les sessions de terminal et termine les demandes Studio. Depuis l’alpha 10, VibeForge ferme la connexion inactive avant de redémarrer. Clique sur **Redémarrer** puis confirme. L’installateur Windows remplace l’application et la relance. Les projets et les préférences sont conservés. Le plugin VibeForge est contrôlé au démarrage et remplacé seulement s’il a changé. Relance Studio si le plugin a changé. Un fichier local non géré est conservé.

Chaque compilation réussie de la branche `v2` reçoit un numéro unique dans GitHub Actions. Les tests précèdent la signature Sigstore du descriptif de version, qui lie la version, le commit et l’empreinte SHA-256 de l’installateur. L’application exige l’identité du workflow `v2.yml` sur `refs/heads/v2` et le fournisseur GitHub Actions. Elle vérifie la signature, le journal de transparence et le fichier téléchargé. Un test Windows rejette les modifications du descriptif et de l’installateur avant la publication dans GitHub Releases. Le flux ne nécessite aucune clé privée permanente dans le dépôt. Réserve les droits d’écriture sur `v2` aux personnes autorisées à diffuser des mises à jour. La signature Sigstore est indépendante de la signature Windows.

## Alpha 16 · Première configuration

L’assistant apparaît une fois après installation ou mise à jour. Sélectionne la connexion avec plugin et terminal, le terminal seul ou le travail hors connexion, puis ton agent par défaut et les autorisations. Pour reprendre ces étapes, ouvre **Paramètres → Autorisations IA → Refaire la configuration**.

- **Je valide chaque demande** est le choix initial. Les confirmations existantes sont conservées.
- **Je sélectionne les actions automatiques** permet de choisir des catégories. Pour les tests du terminal officiel, l’autorisation temporaire de la fenêtre reste limitée à la session.
- **Paramètres → Autorisations IA → Paramètres avancés → IA autorisée à tout faire dans Studio** permet de choisir **Activer l’accès complet**. Ce mode est désactivé par défaut. Il autorise les actions locales prises en charge pour tous les agents et projets de ce PC, y compris les scripts actifs, les modifications directes, les insertions, la console et les captures. Réserve-le à des projets de confiance. La préférence reste active au redémarrage.
- **IA auto · Arrêter** repasse en mode manuel pour les prochaines demandes sans annuler une action déjà lancée. Les accès au compte Roblox, les envois et les générations susceptibles de consommer un quota restent soumis à confirmation. Les permissions propres aux CLI restent indépendantes.

## Alpha 15 · Accueil et connexion Studio

L’accueil affiche les projets récents et ouvre des dossiers vides. Le bouton de pause du paysage mémorise ton choix. L’application respecte la réduction des animations de Windows.

En ouvrant Studio, VibeForge peut lancer son serveur MCP officiel en arrière-plan, sans fenêtre de terminal supplémentaire. La session locale réutilise le même processus pour les demandes successives. La pause ou la fermeture de VibeForge coupe la liaison. **Terminal actif** indique que le serveur a annoncé ses outils. Seule la réponse de Studio permet d’identifier la scène. En mode manuel, les commandes de l’agent restent soumises à confirmation.

Le plugin VibeForge reste actif par défaut pour la sélection, la création de pièces, l’insertion des animations, interfaces et effets et le suivi du code. Pour utiliser uniquement le serveur officiel, active-le dans Studio, puis décoche **Paramètres → Roblox Studio → Utiliser aussi le plugin VibeForge**. Confirme et redémarre Studio. Tu peux réactiver le plugin au même endroit. En l’absence du serveur officiel, laisse le plugin actif.

Les sept générateurs restent accessibles aux agents. Les GLB embarquent les textures de couleur et de relief par défaut (`textured: false` pour une ébauche légère). Les terrains mélangent les couleurs selon la pente, l’altitude et l’humidité dans quatre biomes. Les boutons adaptent le contraste et les dégradés sont orientables. L’animation propose `slerp` pour interpoler les rotations par le chemin court. Chaque émetteur de particules peut varier sa vitesse, sa durée et sa direction. Les sons ajoutent des impacts, un piano synthétisé et un déplacement stéréo. Les matériaux visibles après import dépendent des options de Studio.

## Alpha 14 · Construire sans le serveur officiel

Une sélection vide est normale quand tu commences un jeu. L’agent peut lire les objets avec `inspect_scene` puis `search_scene`, générer des fichiers avec les sept outils `forge_*` et proposer des pièces avec `create_parts`. Le plugin se place automatiquement en édition. VibeForge applique le mode de validation choisi.

`studio_status.connected` indique si le plugin communique avec VibeForge. `nativeDetected` signale la présence du programme MCP officiel sur le disque. Si la découverte ne trouve aucun outil, l’agent reçoit une liste vide, la raison et les opérations encore possibles. La Toolbox, les captures et les tests automatiques nécessitent les outils officiels correspondants. Les fichiers GLB et WAV restent à importer séparément.

Pour les outils officiels, ouvre **Assistant → … → Manage MCP Servers → Enable Studio as MCP server** dans Roblox Studio. Dans VibeForge, ouvre **Paramètres → Roblox Studio → Diagnostic complet**. Relance la session de l’agent après une mise à jour pour recharger ses outils.

## Alpha 13 · Connexion locale dans Studio

Le plugin utilise `localhost` pour joindre VibeForge et associer un profil. Le serveur reste limité à la machine locale. Après la mise à jour, enregistre ton travail, ferme Studio et rouvre-le. Ouvre une place en mode édition. Le panneau **Plugins → VibeForge** doit passer à **Connecté**. Les modifications restent désactivées par défaut.

Si le panneau reste en attente, regarde le code indiqué.

- **VF-LOCAL** — Vérifie que VibeForge est ouvert et que la connexion Studio est active dans l’application.
- **VF-HTTP** — Si Studio présente une demande, vérifie qu’elle concerne VibeForge et `localhost`. Consulte les permissions du plugin si elles sont disponibles.
- **VF-IP** — Studio bloque l’adresse locale. Vérifie la version de Studio et relance-le.
- **VF-APP** — Le service ne correspond pas au plugin. Vérifie le plugin dans les paramètres de VibeForge et relance Studio.
- **VF-SYNC** — La liaison a été interrompue. Le plugin réessaie automatiquement.

## Alpha 11 · Cibler des objets dans Studio

Dans **Plugins → VibeForge**, vérifie le nom de ta scène et sélectionne de 1 à 24 objets dans Workspace. Clique sur **Épingler la sélection** pour garder les mêmes cibles pendant que tu navigues. L’agent peut lire la sélection et la caméra (`scene_context`), chercher par nom ou classe (`search_scene`, 6 000 objets parcourus et 50 résultats maximum) et inspecter plusieurs objets par identifiant de session (`inspect_objects`). Ces outils ne lisent pas le code des scripts.

Pour déplacer, redimensionner, tourner sur l’axe Y local ou recolorer des pièces existantes, épingle les pièces individuellement. En accès complet, les agents peuvent aussi utiliser des identifiants de session vérifiés sans épinglage. Une sélection épinglée garde la priorité. Exemple de demande à l’agent — « Remonte les deux pièces épinglées de 2 studs sans les dupliquer. » L’outil `edit_selection` accepte uniquement des pièces ancrées, déverrouillées et sans liaison rigide à une autre pièce. Les autres outils de création restent indépendants de la sélection.

VibeForge affiche les valeurs avant et après. Accepte ou refuse chaque demande dans l’application. Une pièce modifiée entre-temps, un changement de cible ou une reconnexion invalide l’aperçu. Tu peux annuler une correction dans l’historique de Studio.

## Alpha 10 · Connexion automatique

Lance VibeForge, puis ouvre ton jeu en mode édition. Si Studio était déjà ouvert pendant l’installation du plugin, enregistre ton travail et relance Studio une fois. VibeForge reconnaît ensuite ton jeu dans les deux ordres d’ouverture. La première demande de connexion locale doit être autorisée dans Studio. [Connexion et dépannage](#connecter-studio).

## Alpha 9 · Contrôles Studio et kit de démarrage

- Les nouveaux projets restent vides. **Ajouter le kit** dans l’écran Agents ou Versions crée le dossier `ForgeKit` une fois. Le serveur incrémente un compteur de visites avec `UpdateAsync` dans `VibeForgeVisits_v1`. Studio simule une visite sans joindre le service de données. Le client observe un attribut et affiche une notification animée grâce au module `Interface`. Relis et synchronise les trois scripts depuis Versions, puis lance une partie. Chaque envoi exige ton accord.
- **Paramètres → Roblox Studio → Installer ou vérifier le plugin** relance l’installation automatique de `VibeForgeSyncV2.rbxmx` sous `%LOCALAPPDATA%\Roblox\Plugins`. Relance Studio après un changement. Connecte la scène de test au serveur de VibeForge.
- **Roblox Studio → Vérifier les objets** analyse jusqu’à 400 pièces du dossier Workspace.VibeForge. Après création de pièces, route ou bâtiment, la réponse inclut aussi l’audit du nouveau modèle. Les contrôles utilisent les intersections physiques, la recherche d’appuis verticaux par rayons et la projection de faces de blocs orientés. Un rapport partiel signale les limites de volume ou de voisinage. Une suspension, un assemblage mobile ou un joint volontaire peut déclencher une alerte. Les faces de maillages arbitraires et les appuis latéraux ne sont pas analysés. Aucune réparation géométrique silencieuse.
- **Roblox Studio → Erreurs Studio** affiche localement les 80 dernières erreurs et alertes reçues par le plugin pendant sa connexion. L’outil MCP `studio_output` demande une confirmation distincte. Utilise `session` de `studio_status` puis `after` avec le dernier `cursor` pour les entrées suivantes. Certains secrets courants sont filtrés dans le plugin. Vérifie le contenu de tes logs avant partage. Le filtrage ne garantit pas la confidentialité, surtout dans la console native.
- Pour joindre automatiquement les nouveaux messages du plugin à un test, l’agent renseigne `outputSession` avec cette même session dans `studio_playtest`. L’identifiant natif `studio_id` est distinct. Vérifie dans la demande que les deux désignent la même place. Le scénario mesure le curseur avant les étapes et récupère les événements suivants. Une erreur entraîne `FAIL`, une collecte interrompue ou tronquée empêche `PASS`. La console native reste disponible pour les erreurs de démarrage et les contextes client ou serveur invisibles au plugin. Les données envoyées à un agent dépendent de son fournisseur. Les trois derniers rapports persistent en mémoire dans VibeForge jusqu’à l’arrêt du serveur.
- Les règles Luau et Roblox sont envoyées à chaque initialisation MCP, dans la description de `review_checklist` et directement au lancement de Claude. Elles ne modifient pas les fichiers de configuration des projets. Un agent doit être connecté à ce serveur MCP pour recevoir ses outils. Les clients peuvent ignorer des consignes.
- Exemple de demande à l’agent — « Teste la porte dans la scène sélectionnée. Vérifie le passage, lis les nouvelles erreurs de VibeForge et la console, puis montre-moi une capture. Corrige la source locale si nécessaire, vérifie-la et redemande mon accord avant synchronisation et nouvel essai. »

## Alpha 6 · Vérifier, corriger et rejouer

Ouvre VibeForge et ton projet dans un terminal IA. Pour un premier essai, demande à l’agent « Lis mes critères de test. Construis une porte articulée en bois avec une poignée. Vérifie les trois vues, corrige les défauts visibles et montre-moi le résultat avant tout envoi. »

Les cinq guides couvrent le game design, la programmation, l’économie, la construction et la monétisation. Ils sont accessibles par `consult_expert`, les ressources et les prompts MCP. Les clients décident des outils qu’ils invoquent et doivent accepter les images pour pouvoir les examiner. Ces guides orientent l’agent déjà installé.

- `preview_model` renvoie trois vues locales du dernier modèle ou terrain choisi, dont une à mi-animation. C’est le rendu Three.js de VibeForge. Vérifie les collisions et la lumière dans Studio.
- `check_luau` compile une source sans l’exécuter. `audit_project` suggère des lignes à relire dans les scripts. Ce contrôle textuel peut se tromper. `simulate_economy` compare trois groupes de 512 joueurs simulés pour un achat gratuit en monnaie du jeu.
- **Versions → Tests Studio** permet d’ajouter jusqu’à 40 critères au projet. Seul l’utilisateur peut les cocher dans ce panneau. `review_checklist` les lit avec les trois derniers rapports. Les captures du dernier test restent consultables dans la fenêtre. La liste et les résultats sont en mémoire jusqu’à l’arrêt du serveur.
- Dans une place de test, active le MCP de Studio et demande à l’agent de découvrir les schémas avec `studio_native` et `discover`, de sélectionner ton instance et de vérifier son état. Le démarrage et l’arrêt de la partie nécessitent chacun une autorisation séparée.
- `studio_playtest` lance sur confirmation de 1 à 12 étapes sur la même instance. Il permet de lire des objets, simuler des commandes et recueillir des preuves, avec lecture finale de la console et jusqu’à trois captures. Relis le scénario, car les interactions peuvent déclencher la logique de ton jeu. Les résultats sont communiqués au client IA. Le texte de la console peut inclure des erreurs plus anciennes.
- Chaque vérification `expect` cherche un texte littéral sensible à la casse. `reject` signale une expression interdite. `PASS` exige une preuve positive en lecture. Un incident d’outil ou l’absence de preuve peut donner `INCONCLUSIVE`. `FAIL` signale une assertion manquée ou un indice d’erreur. Les images restent à examiner.
- Après un échec, l’assistant peut corriger la source et rejouer le scénario avec `{"replay":true}` deux fois dans la même session MCP. Chaque relance demande confirmation, comme chaque modification de scène et chaque envoi Roblox. En cas de refus, le scénario mémorisé est abandonné. C’est l’assistant choisi qui décide de la correction et sollicite les outils. Aucun agent autonome n’est lancé en arrière-plan.

## Versions, équipe et sauvegarde en ligne

Dans **Versions → Notes**, chaque membre peut commenter une version précise. Les 100 derniers messages de la version sont visibles après synchronisation et réouverture des notes. Les noms sont déclaratifs. Les accès dépendent du dossier choisi.

À partir de trois sauvegardes, **Fusionner** propose de sélectionner la base commune puis les contributions A et B. Les changements indépendants, suppressions comprises, sont repris automatiquement. Si le même fichier diverge, compare les extraits et choisis le fichier entier à garder. Les 20 premiers conflits de scripts courts affichent jusqu’à 2 400 caractères par côté. Le résultat est une copie distincte. Sauvegarde le travail en cours avant de le sélectionner. La fusion concerne les fichiers compatibles enregistrés, sans édition simultanée.


Après ouverture du projet, **Versions → Enregistrer** crée une version locale sans ajouter de fichier au jeu. Les fichiers identiques ne sont conservés qu’une fois par historique. La liste présente les 100 versions les plus récentes. **Comparer** indique les fichiers différents. **Restaurer une copie** vérifie les empreintes SHA-256 et écrit une nouvelle arborescence dans le dossier parent que tu choisis. Ouvre-la via **Ouvrir un dossier**. L’original reste intact.

Pour travailler à plusieurs, crée un dossier OneDrive synchronisé sur ton PC et réservé à un seul jeu, séparé du dossier de travail. Partage-le avec les membres de confiance qui doivent y écrire. Chaque membre ouvre sa propre copie de travail, choisit **Versions → Sauvegarde et équipe**, saisit un nom distinct et sélectionne sa copie synchronisée du même dossier partagé. Enregistre une version, attends la fin de la synchronisation du fournisseur, puis actualise l’historique sur l’autre PC. Compare et restaure les contributions dans des copies distinctes. Pas de fusion simultanée. Le fournisseur du dossier gère l’accès, les quotas et le transfert. Le succès local ne prouve pas l’arrivée en ligne.

La sauvegarde automatique est facultative et concerne le projet actif toutes les 28 secondes environ pendant que l’application est ouverte. Elle conserve Lua, Luau, TS, TSX, project.json, modèles et places Roblox, GLB, PNG, JPG, JPEG, WAV et les créations compatibles. Limites de 24 Mio par fichier, 256 Mio et 4 000 fichiers par version. Les dossiers cachés sauf les créations VibeForge, les dépendances usuelles, les liens symboliques et certains noms sensibles sont exclus. Les fichiers peuvent contenir des secrets en clair. Vérifie le contenu avant de partager. Ne place jamais un historique partagé dans le dossier de travail.

## Code et Studio

Après connexion du plugin en édition, ouvre **Versions → Suivre les fichiers**. Les scripts Lua et Luau existants et modifiés sont détectés, stabilisés et compilés localement sans être exécutés. Un accord est requis pour chaque fichier envoyé. Le suivi s’arrête en cas de refus, d’erreur ou de changement de scène. Relance-le après correction. La suppression d’un fichier local conserve sa copie Studio. Les modifications faites dans Studio ne reviennent pas sur disque. Un conflit bloque le remplacement. Maximum de 100 000 octets par script et 4 Mo de sources.

Les fichiers *.server.luau rejoignent ServerScriptService, *.client.luau rejoignent StarterPlayerScripts et les autres deviennent des ModuleScript dans ReplicatedStorage. Les suffixes .lua fonctionnent aussi. Chaque destination dispose de son dossier VibeForge. Les scripts synchronisés pourront s’exécuter pendant la prochaine partie. Relis le code avant confirmation et utilise une place de test. Garde toute logique confidentielle côté serveur. Les brouillons créés avec create_script restent désactivés.

Active le MCP officiel de Studio pour utiliser studio_native. Demande à l’agent de découvrir les outils avec discover et d’identifier la fenêtre via list_roblox_studios. Les opérations prises en charge dépendent de la version de Studio. VibeForge relaie sur confirmation les recherches, lectures de scripts, captures, consoles, commandes de test, entrées utilisateur et certaines générations. Les résultats peuvent aller au fournisseur de ton agent. Certaines générations peuvent consommer du quota. L’outil ne donne ni accès générique à Open Cloud ni exécution libre de Luau. Vérifie les permissions dans Studio. [Outils officiels](https://create.roblox.com/docs/studio/mcp).

## Dictée locale

Dans un terminal, clique sur le micro ou presse **Ctrl + Espace**. Le pack vocal facultatif télécharge environ 82 Mo au premier usage. L’app vérifie les empreintes du [moteur whisper.cpp 1.8.2](https://github.com/ggml-org/whisper.cpp/releases/tag/v1.8.2) et du [modèle Tiny multilingue](https://huggingface.co/ggerganov/whisper.cpp/blob/main/ggml-tiny.bin). Choisis une des 25 langues, autorise le microphone, dicte 60 secondes au maximum puis relis la transcription. La précision dépend de la langue, du bruit et du modèle. La transcription est locale, les fichiers temporaires sont retirés après traitement. **Insérer sans envoyer** colle une seule ligne dans le terminal. Windows + H reste une solution de repli dans la zone de texte. Pour libérer l’espace du pack, ferme VibeForge puis retire uniquement %LOCALAPPDATA%/VibeForge2/voice-182.

## Outils créatifs réservés aux agents

Dans cette version, `textured` ajoute des cartes PNG procédurales intégrées aux GLB. `lobby` aménage le rez-de-chaussée. Pour animer des pièces, crée jusqu’à 16 entrées `hinges` avec pivot, axe, durée, angle et rotation continue facultative. Chaque pièce référence son pivot par `hinge` à partir de 1. Les coordonnées sont en mètres. L’animation GLB ne crée pas de contraintes physiques Roblox. `warp` et `terraces` modifient le relief avant les couloirs.

Pour les compositions personnalisées, `autoFit` corrige les débordements de cadres avant export et estime la taille du texte. Vérifie le résultat sur mobile. Les interfaces proposent aussi bordures et dégradés. `loopBlend` raccorde la fin des pistes au début. `curve` anime couleur, opacité et taille des particules avec 2 à 10 clés. Les voix audio gèrent trémolo, maintien, modulation de fréquence, balayage et largeur stéréo. Les notes utilisent aussi `grid` et `swing`.


- 3D et terrain. Les grands GLB sont découpés sans simplification avec un maximum de 20 000 triangles par maillage. Le budget est revérifié pour les envois GLB. Les tubes suivent un chemin de points 3D. Des corridors avec hauteur et bord progressif permettent de creuser un chenal ou d’aplanir un terrain.
- Interface et animation. Les boutons peuvent basculer la visibilité d’un calque. L’animation accepte la symétrie, les rotations par le chemin court et des marqueurs de synchronisation. Lecture à vitesse normale, 0,25 ou 0,1.
- Effets. Les couches acceptent délai, rafale, rotation, étirement et flash. La prévisualisation des rafales se répète. Dans Studio, le déclenchement initial ne crée pas de logique de jeu récurrente.
- Sons et musique. Les couches et notes personnalisées proposent stéréo, panoramique, réverbération, 44,1 kHz, corde pincée, synthèse FM et cuivres. Voir [les paramètres](src-tauri/src/tools.json).

## Compte Roblox et confirmations

L’accueil commence vide. L’ancien historique reste local, sans réimport automatique. Utilise **Ouvrir un dossier** pour retrouver un projet existant. **Nouveau projet** crée uniquement un dossier vide. La consultation de la bibliothèque ne crée aucun fichier. Les générateurs écrivent dans `.vibeforge/assets` uniquement lorsque tu les utilises. Les boutons « … » permettent de choisir une illustration locale, d’épingler un projet ou de le retirer de l’historique.

**Profil Studio** — Dans VibeForge, choisis **Connexion → Associer via Studio**. Après mise à jour, relance Roblox Studio et ouvre **Plugins → VibeForge → Lier mon profil**. Le plugin communique l’identifiant du compte Studio sur le port local 49174 pendant la demande. Le profil utilise les données publiques de Roblox. Cette association ne confère aucun droit Open Cloud.

**Accès du compte** — Le propriétaire de VibeForge doit [enregistrer une application OAuth Roblox](https://create.roblox.com/docs/cloud/auth/oauth2-registration) pour les clients publics avec PKCE. L’intégration par navigateur est prévue pour le test local sous Windows, avec le retour exact `http://localhost:49175/oauth/callback`. Configure `openid`, `profile`, `universe:read`, `asset:read` et `asset:write` dans Roblox. Ajoute le Client ID public à la variable de dépôt GitHub Actions `ROBLOX_CLIENT_ID` avant compilation ou dans **Connexion → Configurer la connexion web**. N’entre jamais de secret, cookie ou mot de passe dans VibeForge. Vérifie le nom de l’application et les ressources choisies sur Roblox. La diffusion au public dépend de l’approbation Roblox et des URL de retour autorisées. Le profil Studio reste disponible sans enregistrement.

Dans **Connexion**, sélectionne uniquement les accès voulus. Le jeton d’accès reste en mémoire dans le processus de bureau. Il faut se reconnecter à expiration ou après fermeture. **Déconnecter** oublie l’accès local. Pour révoquer le consentement chez Roblox, utilise les paramètres du compte Roblox. Arrête aussi le serveur pour couper l’accès à Studio.

**Actions des agents** — Vérifie que la connexion locale est active. Les lectures Open Cloud et les envois de fichiers vers le compte Roblox demandent une confirmation distincte. Les modifications locales suivent ton réglage. Un refus, la touche Échap ou 90 secondes sans réponse annulent la demande. En mode test, les modifications de la scène sont suspendues. Ces protections s’appliquent aux outils VibeForge. Elles ne contrôlent pas les actions indépendantes d’un CLI exécuté avec ses propres identifiants.

- `roblox_read` consulte les métadonnées d’une expérience ou d’une création autorisée par son identifiant, ou vérifie une opération d’import. Indique `kind` parmi `universe`, `asset` et `operation`, puis `id` sous forme de chaîne.
- `roblox_upload` crée un fichier sur le compte personnel connecté. Fournis un nom et un chemin relatif au projet, par exemple `models/garage.glb`. Cette version accepte les fichiers GLB, PNG, JPEG et WAV, jusqu’à 20 Mo. La demande affiche le destinataire et le chemin complet. Le fichier envoyé est celui lu avant confirmation. [Roblox traite ensuite l’import](https://create.roblox.com/docs/cloud/guides/usage-assets) et peut le refuser. Vérifie le statut de l’opération avant toute nouvelle tentative.
- Aucune mise en ligne automatique du jeu, suppression ou modification d’un asset existant. Les modèles et sons importés doivent encore être placés dans la scène.


## Démarrer

1. Sur [GitHub Releases](https://github.com/mooncity845-cell/VibeForge/releases), ouvre la dernière version Windows du canal `vf-win-`. Télécharge le fichier dont le nom se termine par `x64-setup.exe`.
2. Vérifie sa provenance et son empreinte SHA-256 avec `Get-FileHash` dans PowerShell et la valeur affichée sur GitHub. Lance l’installateur pour ton compte Windows. Si WebView2 manque, sa récupération nécessite Internet.
3. Lance VibeForge. Le diagnostic reste accessible dans les paramètres. Ouvre un dossier existant ou choisis **Nouveau projet** pour créer un dossier local vide. Le premier lancement installe le plugin local. Pour générer des fichiers avec un agent, tu peux choisir un dossier vide et laisser le serveur éteint.
4. Si tu as déjà un CLI installé, choisis **Ajouter un agent**. Connecte-toi dans le terminal de ce fournisseur si nécessaire. Les comptes, quotas et conditions restent ceux du fournisseur. VibeForge ne demande aucune clé API. La présence d’un exécutable ne confirme ni la connexion ni les droits de ton compte.

## Accueil et diagnostic

Les onglets gardent les sessions ouvertes pendant la navigation. La croix sur une carte retire le projet de l’historique sans supprimer son dossier. Ferme ses terminaux avant de le retirer. Les cartes indiquent les sessions locales, sans supposer de correspondance avec une place Roblox.

Le diagnostic distingue la présence de Studio, son processus, le plugin et la réponse du serveur MCP. Si Studio est ouvert, VibeForge recherche `StudioMCP.exe` dans les dossiers Roblox et Roblox Studio de l’utilisateur et de Program Files, y compris les versions précédentes complètes. Le lanceur officiel `mcp.bat` peut départager les emplacements connus sans être exécuté. VibeForge demande la liste des outils par les flux standard. Le processus de diagnostic est fermé après le test avec un délai de réponse de six secondes. Ce test facultatif ne lance aucune action sur la scène. Les installations personnalisées ou utilisant uniquement un lanceur peuvent ne pas être reconnues. Voir la [documentation Roblox](https://create.roblox.com/docs/fr-fr/studio/mcp). Pour refaire le test, ouvre **Paramètres → Roblox Studio → Diagnostic complet**.

L’étape de connexion du projet vérifie successivement le dossier, le serveur local et la liaison du plugin. **Continuer sans attendre** ouvre les agents même si Studio est fermé. Le serveur reste actif jusqu’à son arrêt manuel ou la fermeture de VibeForge.

## Améliorations de l’alpha 3

Les sept outils acceptent de nouvelles options dans les [exemples testés](tests/recipes.json). Les boîtes peuvent avoir des bords arrondis avec `bevel` et le terrain des normales lissées avec `smoothNormals`. Les éléments 2D acceptent une rotation et un alignement. Les pistes d’animation acceptent l’interpolation cubique monotone. Les particules ont une montée progressive et une opacité maximale. Les sons et les notes acceptent le vibrato et un filtre passe-bas à fréquence variable. Les fichiers restent procéduraux.

## Agents

VibeForge cherche `codex`, `claude`, `opencode`, `grok`, `agy` et `powershell` dans le PATH et plusieurs dossiers utilisateur, avec prise en charge des lanceurs npm de Codex, Claude Code et OpenCode via Node. Redémarre l’application après un changement du PATH.

- **Ctrl + Maj + N** ouvre le choix des agents. Jusqu’à quatre terminaux peuvent rester actifs dans la fenêtre, tous projets confondus. Déplace un en-tête sur un autre pour les échanger. Fais glisser une séparation pour redimensionner les panneaux. Double-clique dessus pour rétablir les proportions.
- **Ctrl + K** recherche un projet ou un agent hors du terminal. **Ctrl + Maj + C** copie la sélection du terminal.
- Le serveur MCP est lancé sur les flux standard par le CLI. Codex et Claude Code reçoivent leur configuration en argument, OpenCode v2 par variable d’environnement. Dans Réglages, **Activer MCP** propose un fichier de projet pour Grok (`.grok/config.toml`) et Antigravity (`.agents/mcp_config.json`). Les configurations existantes sont conservées. Ces fichiers peuvent contenir tes chemins Windows locaux. Vérifie-les avant de partager un projet.
- Pour un client configuré à la main, utilise le chemin de `vibeforge.exe` et les deux arguments `--mcp` et le chemin absolu du projet. Les 34 outils sont décrits dans [tools.json](src-tauri/src/tools.json). Les options et la prise en charge de MCP dépendent de la version du client.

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
| Bruitages et musique | Synthèse WAV mono ou stéréo à 22 050 ou 44 100 Hz selon la recette. Import manuel, avec les autorisations audio Roblox requises |

### Contrôle des moteurs par les agents

Les [exemples testés](tests/recipes.json) donnent les arguments complets de chaque moteur, à utiliser avec les outils `forge_*`. Les anciens préréglages fonctionnent toujours.

- **3D** · assemble jusqu’à 256 définitions de pièces avec transformations, répétitions, profils de révolution ou triangles libres. Les maillages comportent des normales, des UV projetées et des matériaux PBR sans textures photographiques. Budget de 60 000 triangles par assemblage.
- **Terrain** · règle le bruit à six octaves, l’érosion thermique, la hauteur d’eau, la fréquence, la graine et le profil insulaire.
- **2D** · compose des calques en coordonnées normalisées, avec texte, dimensions, couleurs et arrondis.
- **Animation** · donne les courbes de rotation et de déplacement par articulation, interpolation linéaire ou lissée et jusqu’à 50 instants distincts.
- **VFX** · combine jusqu’à six émetteurs avec gradients de couleurs et de tailles, accélération, dispersion et frottement.
- **SFX** · superpose des oscillateurs et du bruit, module fréquence et enveloppe, puis applique filtre et écho.
- **Musique** · programme des notes simultanées, leurs hauteurs MIDI, leur timbre et leur durée en temps, jusqu’à 24 secondes de sortie.

La détection de Studio indique seulement que son processus Windows est ouvert. Seule la liaison avec VibeForge confirme la connexion à une scène. Le rendu de l’aperçu peut différer de Studio. Les créations s’accumulent dans le dossier du jeu. L’interface liste au plus 500 entrées récentes.

## Connecter Studio

1. Au lancement, VibeForge installe ou actualise son plugin et démarre sa liaison locale. Ouvre une place en mode édition. Une installation ou un changement du plugin nécessite de relancer Studio s’il était déjà ouvert. Si Roblox le demande, autorise le plugin à communiquer avec `localhost`. Aucune clé à saisir, aucune publication nécessaire. [Aide Roblox sur les permissions HTTP des plugins](https://create.roblox.com/docs/fr-fr/cloud-services/http-service).
2. Si plusieurs scènes attendent, clique sur l’indicateur de Studio en haut à droite et choisis la bonne fenêtre. Pour reconnaître deux scènes du même nom, ouvre **Plugins → VibeForge** et compare les six caractères. Une scène déjà connectée garde la priorité lors de l’ouverture d’une autre fenêtre. Les projets et agents ouverts partagent la scène sélectionnée.
3. La scène est modifiable dès la connexion en mode édition. Le plugin suit les passages en mode test. Un changement de scène invalide les anciennes références. **Cadrer la sélection** recentre la caméra sur les objets choisis.
4. Si VibeForge reste fermé, le plugin espace ses tentatives locales jusqu’à huit secondes. **Mettre en pause** dans le plugin suspend la recherche dans cette scène jusqu’à reprise ou réouverture. Dans l’application, **Mettre en pause** coupe le serveur et désactive la connexion automatique pour les prochains lancements. **Reprendre la connexion** la réactive. L’option se trouve aussi dans **Paramètres → Roblox Studio**.
5. En cas de blocage, vérifie les permissions HTTP du plugin dans Studio puis reprends la connexion. Dans VibeForge, utilise **Paramètres → Roblox Studio → Installer ou vérifier le plugin** et relance Studio. Si le port est occupé, ferme l’autre instance de VibeForge. La liaison VibeForge est indépendante du MCP officiel de Studio et de l’association du compte Roblox.

Le serveur écoute uniquement sur `127.0.0.1:49173`. La recherche initiale utilise une preuve distincte et ne transmet ni nom de place ni code. Garde privés les fichiers locaux `%LOCALAPPDATA%\Roblox\Plugins\VibeForgeSyncV2.rbxmx` et `%LOCALAPPDATA%\VibeForge2\sync.keys`. Pour retirer le plugin, ferme les deux applications puis supprime uniquement ce fichier rbxmx. Il sera réinstallé au prochain démarrage de VibeForge.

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


## Plugin 5 · Construire et vérifier

- `survey_scene` regroupe caméra, sélection, objets proches et surfaces mesurées sur une grille de 1, 9 ou 25 rayons. Un toit peut être le premier obstacle.
- `create_parts` accepte une origine, une rotation autour de Y et une clé unique par modèle. Une nouvelle demande avec la même clé renvoie le modèle existant sans le modifier.
- `apply_script` prend la session de `studio_status` et le chemin relatif du fichier Luau. VibeForge compile le fichier puis transmet la version vérifiée à Studio avec les contrôles de conflit de Live Sync. L’agent doit tester le comportement en jeu séparément.

## IA locale avec Qwen

L’onglet **IA locale** se trouve sur l’accueil et dans chaque projet. Il fonctionne sans terminal d’agent et sans compte cloud. Ouvrir **IA locale** prépare automatiquement Qwen. La première ouverture peut télécharger environ 1,14 Go depuis GitHub et Hugging Face. Les composants déjà disponibles sont réutilisés. Vous pouvez écrire pendant le téléchargement, cliquer sur **Annuler**, puis sur **Reprendre** pour récupérer le reste si le serveur le permet. Le téléchargement continue si vous changez d’onglet. Les empreintes SHA-256 sont vérifiées avant utilisation.

VibeForge utilise llama.cpp existant ou installe une copie CPU privée, limitée au profil Windows. Le modèle Qwen2.5 Coder 1.5B Q4_K_M et le moteur privé sont dans `%LOCALAPPDATA%\VibeForge2\models`. Les adaptateurs StudioMind déjà installés sont conservés. Pour un premier import, **Ajouter StudioMind** propose de sélectionner votre propre fichier GGUF compatible depuis le disque. Choisissez uniquement un fichier de confiance. Les poids restent locaux.

La connexion à llama.cpp utilise la boucle locale avec une clé de session, trois threads CPU et un contexte de 2 048 jetons. Prévoir au moins 1 650 Mio disponibles au lancement. Le moteur se décharge après 75 secondes d’inactivité, à la fermeture ou sur demande. Le message suivant le relance automatiquement. Les discussions sont conservées en mémoire par projet, avec un seul échange précédent transmis au modèle.

Ouvrez votre place dans Roblox Studio comme d’habitude. Cliquez sur le nom de scène pour joindre un extrait des noms et types d’objets au prochain message. En mode MCP seul, le bouton joint la liste des fenêtres Studio. Le plugin Sync permet aussi d’insérer un bloc Luau complet via **Brouillon dans Studio**. Le bouton vérifie la syntaxe et demande un script désactivé dans la scène choisie selon les permissions existantes. Relisez le code et son emplacement avant toute activation. Le modèle ne pilote pas librement les outils.
