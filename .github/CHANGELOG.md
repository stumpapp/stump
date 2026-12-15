<a name="0.1.16"></a>
## 0.1.16 (2026-12-15)

### Added

- 👷‍♂️ Narrow nightly builds to only when actually needed [[8f47ba5](https://github.com/stumpapp/stump/commit/8f47ba5f63fb49e2a09cae1e5f7e14303b1e1cf6)]

### Fixed

- 🐛 Align @types/react-dom so react-router is not bundled twice ([#1596](https://github.com/stumpapp/stump/issues/1596)) [[f608464](https://github.com/stumpapp/stump/commit/f6084644d2d859d27b997c5eb1e4b3f07661e0bb)]

### Miscellaneous

- 🔀 Merge remote-tracking branch &#x27;origin/main&#x27; into nightly [[a75bd0b](https://github.com/stumpapp/stump/commit/a75bd0b03568eed16957328933b000c76090bad7)]


<a name="0.1.15"></a>
## 0.1.15 (2026-12-14)

### Added

- 🔊 Adjust verbosity for API errors [[5fb50e0](https://github.com/stumpapp/stump/commit/5fb50e0bb3109c9567a94646c8d24190466d5a61)]
- ✨ (expo): Add incognito reading modes ([#1551](https://github.com/stumpapp/stump/issues/1551)) [[cb26f13](https://github.com/stumpapp/stump/commit/cb26f130b2a73e1f9f9f4d7686bba9cc4a56f7f1)]
- 🔊 Instrument  at trace level [[9643f0d](https://github.com/stumpapp/stump/commit/9643f0d3e945d9677713b5479c0e67891bb0127f)]
- ✨ (expo): Add compact mode to expo epub reader ([#1549](https://github.com/stumpapp/stump/issues/1549)) [[79fa61a](https://github.com/stumpapp/stump/commit/79fa61af81bc1aff710e0ad53081ad4964c0f75c)]
- ✅ Ignore subpath doc comment test [[ac42693](https://github.com/stumpapp/stump/commit/ac42693eaafa527ebb6c305ac73f751aa80a8340)]
- ✨ Add subpath support for reverse proxy ([#1522](https://github.com/stumpapp/stump/issues/1522)) [[b0d1882](https://github.com/stumpapp/stump/commit/b0d1882875413fedeb58f92b0996938ab725227a)]
- ✨ Metadata-based libraries ([#1495](https://github.com/stumpapp/stump/issues/1495)) [[c519cd2](https://github.com/stumpapp/stump/commit/c519cd29ea2cda274ac87490f86a142c263acea5)]
- ✅ Fix doc comment test and flaky watcher test [[f4d39de](https://github.com/stumpapp/stump/commit/f4d39debd5a0fee5b3bf92111b452c7decac4a92)]

### Changed

- 🔧 (expo): Dedupe tanstack and react in metro.config [[1794723](https://github.com/stumpapp/stump/commit/1794723029d401262d2397abd2b553aa0fa165a0)]
- ⬆️ Update &#x60;css-select&#x60; [[312b17e](https://github.com/stumpapp/stump/commit/312b17ed92a4cee8035bc97cfe1e8c74ef2d42ce)]
- ♻️ Expo polish walkthrough ([#1570](https://github.com/stumpapp/stump/issues/1570)) [[f631389](https://github.com/stumpapp/stump/commit/f631389834c9c0f1aa232471add0ca5a1715dad3)]
- ⬆️ Bump cachix/install-nix-action from 31.11.3 to 32.1.0 ([#1567](https://github.com/stumpapp/stump/issues/1567)) [[bbe6bcc](https://github.com/stumpapp/stump/commit/bbe6bcca6e11bb0a96a783e6825f8fc852f9f0cf)]
- ⬆️ Bump actions/upload-artifact from 7.0.1 to 7.0.2 ([#1565](https://github.com/stumpapp/stump/issues/1565)) [[2f6f6f9](https://github.com/stumpapp/stump/commit/2f6f6f970e15408efb50a8c98abc25307cede9fb)]
- ⬆️ Bump react-native-keyboard-controller from 1.22.7 to 1.24.0 ([#1563](https://github.com/stumpapp/stump/issues/1563)) [[64a190c](https://github.com/stumpapp/stump/commit/64a190c138aa3b95b5b4ff9f677fe5404315e822)]
- ⬆️ Bump @hookform/resolvers from 7.0.1 to 7.0.9 ([#1562](https://github.com/stumpapp/stump/issues/1562)) [[8c3e3c3](https://github.com/stumpapp/stump/commit/8c3e3c3884d2c154a6b7deff084a58978bb50641)]
- 🔧 Switch sea-orm to rustls ([#1556](https://github.com/stumpapp/stump/issues/1556)) [[5f56e2a](https://github.com/stumpapp/stump/commit/5f56e2acc32c86befd86c06b99202f376c5a19ff)]
- 🔧 Mark wifi hardware as optional on Android [[1afb976](https://github.com/stumpapp/stump/commit/1afb976137586f2b239310992cd811d5b8f8ae8c)]
- ♻️ Change page titles order ([#1536](https://github.com/stumpapp/stump/issues/1536)) [[5837b55](https://github.com/stumpapp/stump/commit/5837b55c4fe9e861e0b67a189f7bc8eddfccf266)]

### Removed

- 🔇 Downgrade loud noisy scheme-missing log to trace [[148912d](https://github.com/stumpapp/stump/commit/148912de2962d65362b1426eea868fec98caf42d)]

### Fixed

- 🐛 (postgres): Fix a collection of failing Postgres queries ([#1589](https://github.com/stumpapp/stump/issues/1589)) [[1acde3e](https://github.com/stumpapp/stump/commit/1acde3e27c557780417b7e490f6a54e95ce103d6)]
- 💚 Fix docker arm64 builds ([#1584](https://github.com/stumpapp/stump/issues/1584)) [[5704576](https://github.com/stumpapp/stump/commit/57045762b33f7541d9cbecc25bfcfc8bb3bf64ab)]
- 🐛 (core): Enforce declared and remaining byte bounds in EPUB search ([#1582](https://github.com/stumpapp/stump/issues/1582)) [[0eaad64](https://github.com/stumpapp/stump/commit/0eaad645f818d1255b62be8965da7e807bf1141f)]
- 🐛 Fix content inference for RAR files during upload [[78ade0b](https://github.com/stumpapp/stump/commit/78ade0b53e982054cd542bcaaa565c4b8b292051)]
- 🐛 Include the base path in OPDS v1.2 page streaming links ([#1574](https://github.com/stumpapp/stump/issues/1574)) [[6ed7a67](https://github.com/stumpapp/stump/commit/6ed7a67d7b5fb3ac9bb5276bcfd4662518cda09c)]
- 🐛 (postgres): Add explicit on-conflict target in metadata upserts [[dedb15a](https://github.com/stumpapp/stump/commit/dedb15a19bb319f63a9fcaac7662aaa642b6d39d)]
- 🐛 Fix OPDS v1.2 page streaming with API keys [[cbf4295](https://github.com/stumpapp/stump/commit/cbf4295d9330e606ece3c727e2d06a731cb426de)]
- 🐛 (expo): Fix config to allow imports of CBZs and ZIPs [[fb07449](https://github.com/stumpapp/stump/commit/fb074494f926e9c9d797b213c67a9ab35d7bf5b1)]

### Security

- 🔒 Revoke deleted and locked users&#x27; access [[10f4419](https://github.com/stumpapp/stump/commit/10f44194a6ce4d2c90fe9fcc78a9d556fb7c5dbc)]
- 🔒 Fix smart list update/delete mutations [[319fd82](https://github.com/stumpapp/stump/commit/319fd8208853dda7d58f9eaa71ac8468329df854)]
- 🔒 (graphql): scope series queries to the authenticated user [[b120c6a](https://github.com/stumpapp/stump/commit/b120c6a4148d7ba23655ba8957243d4eb8e128ed)]
- 🔒 Scope book club book resolvers to user access [[3efad3d](https://github.com/stumpapp/stump/commit/3efad3d4c9347c4b2129ae64e43255d921d5329d)]
- 🔒 Sanitize Markdown preview HTML [[8408227](https://github.com/stumpapp/stump/commit/84082272709f72530d96919933447ef583e3c681)]
- 🔒 Prevent OIDC login from sending tokens to other sites [[51547cc](https://github.com/stumpapp/stump/commit/51547cccf7276d70bff420084ea02e284876726a)]

### Miscellaneous

- 📝 Update SECURITY.md [[f97bce6](https://github.com/stumpapp/stump/commit/f97bce61bc34e2fe9f0b3dea1ebf86461556d4fa)]
- 🌐 Update Dutch translation [[936f1c6](https://github.com/stumpapp/stump/commit/936f1c6af61528f43ac21309823eea6dbff16f50)]
- 🌐 Update Slovak translation [[3b3f303](https://github.com/stumpapp/stump/commit/3b3f30365e9011a25f253c38800aebe96a0abfb2)]
- 🌐 Update French translation [[64c62b5](https://github.com/stumpapp/stump/commit/64c62b5173f604ac208bc8de34913a0e213bf2c0)]
- 🔀 Merge pull request [#1575](https://github.com/stumpapp/stump/issues/1575) from stumpapp/weblate-stump-stump [[732c7ab](https://github.com/stumpapp/stump/commit/732c7abfd2021a0344e1e3597bc275e7d575dfe6)]
- 🧑‍💻 Migrate to Oxlint, Oxfmt, and modern Yarn ([#1583](https://github.com/stumpapp/stump/issues/1583)) [[1b3d055](https://github.com/stumpapp/stump/commit/1b3d0553865cc9d8b9913fe7d92fe21554b5666d)]
- 🔀 Merge remote-tracking branch &#x27;origin/nightly&#x27; into nightly [[b280324](https://github.com/stumpapp/stump/commit/b280324fe98ca6dc0d92c1777b46f3dd57d193ef)]
- 🌐 Update Dutch translation [[61dbada](https://github.com/stumpapp/stump/commit/61dbada38ef3f5ab836dcd99f6ebeb4388b8bcfb)]
- 🌐 Update Dutch translation [[76b8456](https://github.com/stumpapp/stump/commit/76b8456df0517d59be87bca46cbacc4c4c7b5155)]
- 🌐 Update Dutch translation [[8ff37da](https://github.com/stumpapp/stump/commit/8ff37dabfc5ccf8498b7586ac0d65eb30811c030)]
- 🌐 Update French translation [[9cad771](https://github.com/stumpapp/stump/commit/9cad771a0ae3b0313d505bc00bc35c33133f13ee)]
- 🔀 Merge pull request [#1535](https://github.com/stumpapp/stump/issues/1535) from stumpapp/weblate-stump-stump [[702ca1e](https://github.com/stumpapp/stump/commit/702ca1e4e483a2a8b518f6303518d1bd1dcf6ab6)]
- 🩹 (expo): Show queued state in download button ([#1541](https://github.com/stumpapp/stump/issues/1541)) [[6482abb](https://github.com/stumpapp/stump/commit/6482abbc145b995fbdc546b4aa7506c7da90eef1)]
-  👷 Add Android APK build ([#1546](https://github.com/stumpapp/stump/issues/1546)) [[f5be03e](https://github.com/stumpapp/stump/commit/f5be03e5e8fce70ad86b2dbbf48718935c808bfc)]
- 🔀 Merge remote-tracking branch &#x27;origin/main&#x27; into nightly [[bc32ab4](https://github.com/stumpapp/stump/commit/bc32ab4288438c741e46eecfffc3ff258221e3e9)]
- 🔀 Merge remote-tracking branch &#x27;origin/main&#x27; into nightly [[1a71388](https://github.com/stumpapp/stump/commit/1a71388b6f05d5fc265bd78a1d6b0584f99fe47c)]


<a name="0.1.14"></a>
## 0.1.14 (2026-11-18)

### Added

- ✅ Fix doc comment test and flaky watcher test [[b680122](https://github.com/stumpapp/stump/commit/b680122c065b3602e883e9e6b99922b29eb2df30)]

### Fixed

- 🐛 Fix SQLite migration startup by forcing transactions ([#1544](https://github.com/stumpapp/stump/issues/1544)) [[bb9ca14](https://github.com/stumpapp/stump/commit/bb9ca14f064b1657aad9de7c9fb317e806f22b35)]


<a name="0.1.13"></a>
## 0.1.13 (2026-11-13)

### Added

- ✨ Persist items-per-page preference in browser ([#1523](https://github.com/stumpapp/stump/issues/1523)) [[71d9481](https://github.com/stumpapp/stump/commit/71d9481e80ef185aabf5be4fc6003882cb2b9f8f)]
- 👷‍♂️ Publish an arm64 Linux server binary ([#1526](https://github.com/stumpapp/stump/issues/1526)) [[ba96bf5](https://github.com/stumpapp/stump/commit/ba96bf5cbc7d224f0c892501b51a34d7d6af5764)]
- ✨ Add reading stats page to web app ([#1517](https://github.com/stumpapp/stump/issues/1517)) [[36f4422](https://github.com/stumpapp/stump/commit/36f442237d0931653cac0394f5a7924141ac9395)]

### Changed

- 🚨 Fix cargo fmt [[93eb5e5](https://github.com/stumpapp/stump/commit/93eb5e53c99fe6606bbe8feb401731e443a0959e)]
- 🚨 Fix desktop import lints [[0a797da](https://github.com/stumpapp/stump/commit/0a797da3159b27848addbb731aa82917710a5679)]
- 🔧 Add wildcards to tsconfig base paths [[15eaa4b](https://github.com/stumpapp/stump/commit/15eaa4b387bb678ad2fb59c12afea2a5c07b70e1)]
- 🚨 Fix clippy lints to added fake data structs [[e3ca1be](https://github.com/stumpapp/stump/commit/e3ca1beaccdd4f77cc20a74a690901e67e58f329)]
- ⬆️ (expo): Upgrade readium ([#1515](https://github.com/stumpapp/stump/issues/1515)) [[7c0da89](https://github.com/stumpapp/stump/commit/7c0da8926f7c433f70fb4bbdbf14fa9721e5868d)]
- ⬆️ Upgrade Storybook to v10 [[ccb8927](https://github.com/stumpapp/stump/commit/ccb8927563322105fdb602b2eb693fccc496fac3)]
- ⬆️ Bump concurrently from 8.2.2 to 10.0.6 ([#1449](https://github.com/stumpapp/stump/issues/1449)) [[7bcf6bd](https://github.com/stumpapp/stump/commit/7bcf6bd1ba2f503350b0a581baf75c85d341df99)]
- ⬆️ Bump babel-loader from 9.2.1 to 10.1.1 ([#1447](https://github.com/stumpapp/stump/issues/1447)) [[2de8fb0](https://github.com/stumpapp/stump/commit/2de8fb0d9ff99bbece0c63193d89328b8c7dcfc7)]
- ⬆️ Bump fast-xml-parser from 5.10.1 to 5.11.2 ([#1499](https://github.com/stumpapp/stump/issues/1499)) [[8120e81](https://github.com/stumpapp/stump/commit/8120e8162b9b004803954ef0dfbfe09c4a7cde44)]
- ⬆️ Upgrade vulnerable dependencies ([#1509](https://github.com/stumpapp/stump/issues/1509)) [[c3bc002](https://github.com/stumpapp/stump/commit/c3bc002ebfeb3764606ded59439a90be0c4bd3a2)]
- ⬆️ (expo): Update to expo SDK 58 ([#1496](https://github.com/stumpapp/stump/issues/1496)) [[d8b61b2](https://github.com/stumpapp/stump/commit/d8b61b21be904ef0707c9f1a9eeae8efbaa81fa2)]
- ⬆️ Bump cachix/install-nix-action from 31.11.1 to 31.11.3 ([#1501](https://github.com/stumpapp/stump/issues/1501)) [[ed55b5d](https://github.com/stumpapp/stump/commit/ed55b5df81a0c414b5c0400526cca50db4e1f037)]
- ⬆️ Bump actions/setup-node from 7.0.0 to 7.1.0 ([#1502](https://github.com/stumpapp/stump/issues/1502)) [[4369741](https://github.com/stumpapp/stump/commit/43697412917d19c889d0bad2b81653f8b7b5533b)]

### Removed

- ➖ (expo): Remove deprecated &#x60;react-native-edge-to-edge&#x60; [[7550d4f](https://github.com/stumpapp/stump/commit/7550d4ff2871a185e2e0b2144cff07e4ae6992fb)]

### Fixed

- 🐛 Fix return page after re-authentication does not contain the page number ([#1527](https://github.com/stumpapp/stump/issues/1527)) [[241c7f7](https://github.com/stumpapp/stump/commit/241c7f73044ed65c711f21c0aed3cb82f32e58ce)]
- 🐛 (expo): Clear local progress if remote was manually cleared ([#1524](https://github.com/stumpapp/stump/issues/1524)) [[01e69fb](https://github.com/stumpapp/stump/commit/01e69fbdfa4efc2d0f18e2aa1de29887e975da39)]
- 💚 Suppress Zod CVE (from cli dev-tool, it is fine) [[d515cf5](https://github.com/stumpapp/stump/commit/d515cf5fc22871bcbe1ac4f351b860f936f0df52)]
- 💚 Bump node version for cve_check.yml [[fa7ac6a](https://github.com/stumpapp/stump/commit/fa7ac6afd05a8db73cb7eed712089ef405ee81d1)]
- 🐛 Fix image loading for EPUBs [[eb969e9](https://github.com/stumpapp/stump/commit/eb969e954452c7146efde586f73c473259b3505a)]
- 🐛 Fix keep_reading query to properly select metadata [[7b6c897](https://github.com/stumpapp/stump/commit/7b6c897c8f8aea0fe70b288c3f6f8b2de2861dcd)]
- 🐛 (expo): Preserve custom headers after login dialog and server edits ([#1506](https://github.com/stumpapp/stump/issues/1506)) [[61633fc](https://github.com/stumpapp/stump/commit/61633fc8da5b039a9e0c295454ba0c0f7c1df04e)]

### Security

- 🔒 Enforce book club feature access in gql [[6a5969d](https://github.com/stumpapp/stump/commit/6a5969d70084319c3e1486459db24ebcca7d91fb)]

### Miscellaneous

- 🌐 Update Italian translation [[1c3b1c6](https://github.com/stumpapp/stump/commit/1c3b1c6c8028f3ca787c3ca9d05c62d31f9fb160)]
- 🔀 Merge pull request [#1531](https://github.com/stumpapp/stump/issues/1531) from stumpapp/weblate-stump-stump [[c4fa226](https://github.com/stumpapp/stump/commit/c4fa22609a2aa187bf47832acfef23358ad5dfa1)]
- 🌐 Update Dutch translation [[bf28c21](https://github.com/stumpapp/stump/commit/bf28c21b33953749595da1fc5385afbd72c16659)]
- 🌐 Update Dutch translation [[bdad7b2](https://github.com/stumpapp/stump/commit/bdad7b2330961abb32d4b7f0f97473b4132058b6)]
- 🌐 Update Italian translation [[71ecdc0](https://github.com/stumpapp/stump/commit/71ecdc04169882ceeffbc7b461e62847f16e7b26)]
- 🌐 Update French translation [[2b90b40](https://github.com/stumpapp/stump/commit/2b90b408512ae23b1eb42f85e28e2bd76a74f474)]
- 🌐 Localize OPDS catalog and feed titles ([#1513](https://github.com/stumpapp/stump/issues/1513)) [[9f019db](https://github.com/stumpapp/stump/commit/9f019dbe887561a92f5f7e6390d251183521cb1a)]
- 🔀 Merge pull request [#1521](https://github.com/stumpapp/stump/issues/1521) from stumpapp/weblate-stump-stump [[04c8cd7](https://github.com/stumpapp/stump/commit/04c8cd765e83f05c1c036d83e54f0b4b818546b8)]
- 🩹 (expo): Increase touch activate surface for journal input [[b8a573b](https://github.com/stumpapp/stump/commit/b8a573bf05ddd174fc31e82446b86251318cc62b)]
- 🌐 Update French translation [[10f7989](https://github.com/stumpapp/stump/commit/10f7989b10e163f3c1247d1cc7ffd9c918f253ad)]
- 🌐 Update German translation [[5ccc374](https://github.com/stumpapp/stump/commit/5ccc3749fa3e705adb22f4057bbbe38992820275)]
- 🔀 Merge pull request [#1518](https://github.com/stumpapp/stump/issues/1518) from stumpapp/weblate-stump-stump [[2e9fb4f](https://github.com/stumpapp/stump/commit/2e9fb4fe4655cfa3e923ac8d4424e76371f9ad97)]
- 🚧 lock notifier API until I actually build out feature [[f7836af](https://github.com/stumpapp/stump/commit/f7836afe59de7c1cd80321be17e6efde57dddeeb)]
- 🔀 Merge pull request [#1514](https://github.com/stumpapp/stump/issues/1514) from stumpapp/weblate-stump-stump [[4c60fa7](https://github.com/stumpapp/stump/commit/4c60fa75c732bb956c8628fe365c12f7c8e8a5d7)]
- 🌐 Update German translation [[3cbba6b](https://github.com/stumpapp/stump/commit/3cbba6b45b8bf741fc112027c96a2628a3321d16)]
- 🔀 Merge remote-tracking branch &#x27;origin/main&#x27; into nightly [[2c7f8af](https://github.com/stumpapp/stump/commit/2c7f8afe228c08f7aeceea6a0eaaa904814dc4b6)]


<a name="0.1.12"></a>
## 0.1.12 (2026-10-31)

### Added

- ✨ Add scanAllLibraries mutation [[bcda78d](https://github.com/stumpapp/stump/commit/bcda78db77f588721f632945521d2bb87f9adc95)]
- ✨ (expo): Basic reading stats ([#1483](https://github.com/stumpapp/stump/issues/1483)) [[fd33122](https://github.com/stumpapp/stump/commit/fd33122a87ad195a5776ad0a64459e71c348f8f1)]

### Changed

- 💄 Fix light-mode styles on image reader controls [[76fd453](https://github.com/stumpapp/stump/commit/76fd4531f6b9a3bee1926dc3ea0391392553889e)]
- 💄 (expo): Fix alignment of session event timestamps [[566b24b](https://github.com/stumpapp/stump/commit/566b24b4f7391875c9fff8ce24953fa7b50c5d01)]
- 💄 Align job overlay with toast styles [[009b87a](https://github.com/stumpapp/stump/commit/009b87a67d81a4f257c9e40fb56e61ed5870cf2c)]
- 🗃️ Add migration to drop topbar and related preferences [[ec0fb23](https://github.com/stumpapp/stump/commit/ec0fb233c13ea24dc555bbca6e1e109292112da3)]
- ⬆️ Upgrade sea orm to v2 ([#1475](https://github.com/stumpapp/stump/issues/1475)) [[67dbed0](https://github.com/stumpapp/stump/commit/67dbed05546801f109e6339af6da7aa818b171d4)]

### Fixed

- 🐛 Fix path normalization for EPUB resources on Windows ([#1437](https://github.com/stumpapp/stump/issues/1437)) [[7997b22](https://github.com/stumpapp/stump/commit/7997b225bb24012564c0f6db695ebca5a0948e5d)]
- 🐛 Fix empty public_url breaking OIDC auth [[906c1a4](https://github.com/stumpapp/stump/commit/906c1a497f06caa1fcea264ab7c81b8ea48dd07f)]
- 🐛 Hide unusable cover options in thumbnail selectors ([#1491](https://github.com/stumpapp/stump/issues/1491)) [[9f5452b](https://github.com/stumpapp/stump/commit/9f5452bdb2737dd25e6e2f2c596bb4a36f023712)]
- 🐛 Fix links to library router not respecting default view [[db6521f](https://github.com/stumpapp/stump/commit/db6521ffe88a99bc8e2dd01788f1ff5c236708e4)]
- 🐛 (expo): Fix small collection of timeline bugs ([#1485](https://github.com/stumpapp/stump/issues/1485)) [[f436c22](https://github.com/stumpapp/stump/commit/f436c225922043d42338dab98d7241aab1200f55)]
- 🐛 Set user on KOReader reading device upsert ([#1481](https://github.com/stumpapp/stump/issues/1481)) [[d7399df](https://github.com/stumpapp/stump/commit/d7399dfc21d9107f2efdd6a86501e49a3f0f38bf)]

### Security

- 🔒 Validate image uploads by content and enforce valid image responses [[1fa47aa](https://github.com/stumpapp/stump/commit/1fa47aaf5d9ab5647dac3c71844ffeb187a64eae)]
- 🔒 Fix upload path traversal in book/series upload mutations [[398c911](https://github.com/stumpapp/stump/commit/398c91168c9030fe3307bc4bd2ba1e6a20d79c70)]

### Miscellaneous

- 🧑‍💻 Monorepo cleanup and consolidation ([#1494](https://github.com/stumpapp/stump/issues/1494)) [[cfc140e](https://github.com/stumpapp/stump/commit/cfc140eb5a5ea8c4ea9ae0eaf44c59cd50f34666)]
- 🌐 Update Simplified Chinese translations ([#1488](https://github.com/stumpapp/stump/issues/1488)) [[ba8db1b](https://github.com/stumpapp/stump/commit/ba8db1b4e4b733f40f7d35b912cdc370006410f4)]
- 🩹 Fix annoying stutter navigating between series [[6b6581f](https://github.com/stumpapp/stump/commit/6b6581f0d9495480501cf8497f6afa010ac61e96)]
- 🩹 (expo): Fix my activity tint background [[ad0989e](https://github.com/stumpapp/stump/commit/ad0989eecfa18da41767268aee4daf6411106e1e)]
- 🔀 Merge remote-tracking branch &#x27;origin/nightly&#x27; into web-polish [[0b323eb](https://github.com/stumpapp/stump/commit/0b323eb3a912c3dd1d7ea72b96c9b2b580b8ce18)]
- 📝 Update documentation [[0a747f6](https://github.com/stumpapp/stump/commit/0a747f63d4d0f4db0ed66a593fd76d5f1e89e54b)]
- 🌐 Reorganize existing translations to new homes [[2d0df54](https://github.com/stumpapp/stump/commit/2d0df54dd0e91c7ec7bd1ccf64dfb9fa8eb6cbd2)]
- 🚧 Update create emailer layout, align dialog styles, fix lints, fix tests [[0b71f4f](https://github.com/stumpapp/stump/commit/0b71f4f7fc23b5cca018a4254c5439314b5b513b)]
- 🔀 Merge remote-tracking branch &#x27;origin/nightly&#x27; into web-polish [[476ebb2](https://github.com/stumpapp/stump/commit/476ebb2caf3b2d4d9b86b0bd1a10b203cbadf2d0)]
- 🚧 refactor book overview and many misc changes while moving through ui [[e62242f](https://github.com/stumpapp/stump/commit/e62242f196cc9a040ce6d6925e46a47dc15664c9)]
- 🚧 refactor sidebar and page layout components to more consistent system [[47bf507](https://github.com/stumpapp/stump/commit/47bf507fb5705f89bee031df2b226b891c6400c2)]
- 🚧 refactor stepped forms, card-ify chunk of library settings [[1097ebf](https://github.com/stumpapp/stump/commit/1097ebf76a4cd6cd419c35151848c4e681762a8c)]
- 🔀 Merge remote-tracking branch &#x27;origin/main&#x27; into nightly [[5051ccc](https://github.com/stumpapp/stump/commit/5051ccc362d9aa41236f996bd6034a6baea811cb)]


<a name="0.1.11"></a>
## 0.1.11 (2026-10-18)

### Added

- ✨ Reading timeline improvements and basic journal support ([#1472](https://github.com/stumpapp/stump/issues/1472)) [[87585d4](https://github.com/stumpapp/stump/commit/87585d434f4b4046509a3d67ed8bf275c86551c1)]
- ✨ (expo) Add a persistent System theme option ([#1458](https://github.com/stumpapp/stump/issues/1458)) [[6dbd3b2](https://github.com/stumpapp/stump/commit/6dbd3b29160ccc0f8c876939e69b8964528c85e5)]
- ✨ Reading timeline foundations ([#1460](https://github.com/stumpapp/stump/issues/1460)) [[b988179](https://github.com/stumpapp/stump/commit/b988179fa50065bcc5fdc10a016d1739d25df5df)]

### Changed

- ♻️ Improve series position ordering of books ([#1473](https://github.com/stumpapp/stump/issues/1473)) [[dc8c58a](https://github.com/stumpapp/stump/commit/dc8c58ab0a16e043b59f1e938cc67a616ac00689)]
- 🔧 Remove vscode configs [[a09cfcb](https://github.com/stumpapp/stump/commit/a09cfcb728b578b399cae280a9e9b567a1203772)]
- ♻️ Reorganize localization ([#1469](https://github.com/stumpapp/stump/issues/1469)) [[9f581e1](https://github.com/stumpapp/stump/commit/9f581e191d42a61d61d28b93e283b4dc19fec515)]
- ♻️ Upgrade to OPDS v2 stable progression API ([#1440](https://github.com/stumpapp/stump/issues/1440)) [[7ddbed5](https://github.com/stumpapp/stump/commit/7ddbed522d95ceb17368fde95e4494b40b07ecc0)]
- ⬆️ Fix  vulnerability [[c78e9c4](https://github.com/stumpapp/stump/commit/c78e9c4a53c94a6267ab0fcbf0ff343fa6553982)]
- ⬆️ Bump actions/download-artifact from 4 to 8 ([#1451](https://github.com/stumpapp/stump/issues/1451)) [[a5332b0](https://github.com/stumpapp/stump/commit/a5332b03f01fa8c36ad29cd062d7fddaf61a74eb)]
- ⬆️ Bump @tanstack/react-virtual from 3.10.8 to 3.14.13 ([#1450](https://github.com/stumpapp/stump/issues/1450)) [[eb718ac](https://github.com/stumpapp/stump/commit/eb718ac1e373c79f7019ce31d0ed6f096c2a2cd9)]
- ⬆️ Bump actions/checkout from 3 to 7 ([#1452](https://github.com/stumpapp/stump/issues/1452)) [[fca73bb](https://github.com/stumpapp/stump/commit/fca73bbc9c3212439cd011c150f8bd030e7c1691)]
- ⬆️ Bump react-native-web from 0.21.2 to 0.21.3 ([#1445](https://github.com/stumpapp/stump/issues/1445)) [[7816457](https://github.com/stumpapp/stump/commit/781645728a130ec52845d9857fcaa04f7b618374)]
- ♻️ (expo) Add &#x60;Alert&#x60; stub with prettier jetpack compose dialog for Android ([#1439](https://github.com/stumpapp/stump/issues/1439)) [[d3ce23b](https://github.com/stumpapp/stump/commit/d3ce23b6788d3f8b6344d8bb2fbcc2068b91a52f)]

### Fixed

- 🐛 Detect and delete duplicate media during oneshot conversion ([#1477](https://github.com/stumpapp/stump/issues/1477)) [[c16d207](https://github.com/stumpapp/stump/commit/c16d207c1d0b3425bb99db1f3ad326a06b2efee2)]
- 🐛 Return 404 for EPUBs without a cover image ([#1471](https://github.com/stumpapp/stump/issues/1471)) [[d153ca7](https://github.com/stumpapp/stump/commit/d153ca73a21db4df42204faa9f9e0e05fbcadc32)]
- 🐛 Delete stored mtimes after library deletion ([#1467](https://github.com/stumpapp/stump/issues/1467)) [[a262043](https://github.com/stumpapp/stump/commit/a2620430d631dee343d5cd4b883589e20e560fcc)]
- 🐛 Fix incomplete OPDS 2.0 catalog pagination ([#1444](https://github.com/stumpapp/stump/issues/1444)) [[daa509f](https://github.com/stumpapp/stump/commit/daa509fbb29e5ec5ee1bb368ec1979319759b34a)]
- 🐛 Respect spine &#x60;page-progression-direction&#x60; in Readium manifests ([#1438](https://github.com/stumpapp/stump/issues/1438)) [[ddb8788](https://github.com/stumpapp/stump/commit/ddb8788679d5e108b1f4a34ec364a36d5c619cea)]
- 🐛 Ignore case for client-side extension matching [[ecdcaf7](https://github.com/stumpapp/stump/commit/ecdcaf769754e4d3a9c98b99880bb08b90b8d6ea)]
- 🐛 (expo) Fix importing files shared via content:// URIs ([#1416](https://github.com/stumpapp/stump/issues/1416)) [[1668da2](https://github.com/stumpapp/stump/commit/1668da2eff6ac7126f49c65b87bba1685998d55a)]

### Security

- 🔒 patch CVEs and add audit allowlist support [[c637fa2](https://github.com/stumpapp/stump/commit/c637fa2ea45c34e532b8822d8fa0e11c9f011ccf)]

### Miscellaneous

- 🩹 Print more meaningful message for config parse failures ([#1468](https://github.com/stumpapp/stump/issues/1468)) [[9a06681](https://github.com/stumpapp/stump/commit/9a0668105478c3a75bbe5071e24ac4607da3c8b6)]
- 🩹 (expo): Fix session detail thumbnail size for Android [[1bc7e8d](https://github.com/stumpapp/stump/commit/1bc7e8d57dd42cb16519a529f72e7fa79d2acada)]
- 🌐 Update German translation [[fb35c7b](https://github.com/stumpapp/stump/commit/fb35c7ba1837c0622f91fcf283ed3275f6f5cf46)]
- 🌐 Update Spanish translation [[d1516b5](https://github.com/stumpapp/stump/commit/d1516b5f8a58893d93865e500e7eb50691c72ae6)]
- 🔀 Merge pull request [#1459](https://github.com/stumpapp/stump/issues/1459) from stumpapp/weblate-stump-stump [[4213ad6](https://github.com/stumpapp/stump/commit/4213ad6bc3572c6ba0df4b58cf894855ba83353a)]
- 🌐 Update Korean translations ([#1456](https://github.com/stumpapp/stump/issues/1456)) [[7752c39](https://github.com/stumpapp/stump/commit/7752c393f3125c479affe2dd8588d6254fd1ad89)]
- 🌐 Update Chinese (Traditional Han script) translation [[89f4b3d](https://github.com/stumpapp/stump/commit/89f4b3d87a0092b9554e75e0ab87653a462e2fd3)]
- 🌐 Update Italian translation [[f7f057f](https://github.com/stumpapp/stump/commit/f7f057fb8973e633125b63dcd6626c5022bc4fc1)]
- 🌐 Update Swedish translation [[de83d59](https://github.com/stumpapp/stump/commit/de83d5982679d3d964835deede1bf150f83abb07)]
- 🌐 Add Slovak translation [[9db27ab](https://github.com/stumpapp/stump/commit/9db27abec1bdd68ad9f181c6612dab278a7cad1e)]
- 🌐 Update Chinese (Simplified Han script) translation [[cf7b2df](https://github.com/stumpapp/stump/commit/cf7b2df883d9eaa3ab6cdbb208c3e7810bd3caf1)]
- 🌐 Update German translation [[93af210](https://github.com/stumpapp/stump/commit/93af210160001771216fd42209f32474290efda8)]
- 🩹 Extend allowlist for additional false-positive vulns [[e819251](https://github.com/stumpapp/stump/commit/e81925173313eeebd90b6e85e66090d2f2b7995b)]
- 🔀 Merge pull request [#1433](https://github.com/stumpapp/stump/issues/1433) from stumpapp/weblate-stump-stump [[18df53f](https://github.com/stumpapp/stump/commit/18df53f9bc68cc7544d6d04fb2307b9ffd85e2ae)]
- 🩹 (expo): Ensure test URL button loader fits and has correct colors [[a7912a8](https://github.com/stumpapp/stump/commit/a7912a8870876e6eeaee4ea8c5cb29a979692702)]
- 🩹 (expo) Fix brightness sync for Android [[fdb8749](https://github.com/stumpapp/stump/commit/fdb874909b178051d904af7e973a27ca9296d43e)]
- 🩹 (expo) Fix external link taps for Android ebooks [[e700d3e](https://github.com/stumpapp/stump/commit/e700d3e6b7593086cc6bb36ee3099c0c7d5a2d9f)]
- 🩹 (expo) Set &#x60;allowHardware&#x60; to false to fix OIDC crash [[0c3b1e9](https://github.com/stumpapp/stump/commit/0c3b1e98657976442a50098cb2356194a37510c7)]


<a name="0.1.10"></a>
## 0.1.10 (2026-09-21)

### Fixed

- 🐛 Fix metadata editor delete squeezed against next tag ([#1431](https://github.com/stumpapp/stump/issues/1431)) [[766c734](https://github.com/stumpapp/stump/commit/766c7347dbc0a2fc8c93d04a8f922db3b5a41ba8)]

### Security

- 🔒 Prevent custom api keys from inheriting server owner flag [[44e1de1](https://github.com/stumpapp/stump/commit/44e1de12dd058bc27d40323cf495fe751088b364)]


<a name="0.1.9"></a>
## 0.1.9 (2026-09-19)

### Added

- ✨ Support &#x60;a&#x60;/&#x60;d&#x60; page turning in image reader ([#1425](https://github.com/stumpapp/stump/issues/1425)) [[5fddf1b](https://github.com/stumpapp/stump/commit/5fddf1bbf52635b86278d05d5bf5c6bb1bc13086)]

### Fixed

- 🐛 Fix ReadMore description flicker/re-render on expand ([#1419](https://github.com/stumpapp/stump/issues/1419)) [[4a5b53f](https://github.com/stumpapp/stump/commit/4a5b53f1ecc806dff6853ad15592bbe6b753b442)]
- 🐛 (expo,android) Use sheet store and fix preferences lifecycle in native module ([#1426](https://github.com/stumpapp/stump/issues/1426)) [[cf34160](https://github.com/stumpapp/stump/commit/cf341607f52ec16fa467e9b32327686620f1cbb9)]

### Security

- 🔒 Fix security audit findings [[3d58542](https://github.com/stumpapp/stump/commit/3d5854228d8f314f36ed6aeb9a4714cc4c30ed50)]

### Miscellaneous

- 🔀 Merge remote-tracking branch &#x27;origin/main&#x27; into nightly [[17d834e](https://github.com/stumpapp/stump/commit/17d834e77317ba2ed7de3bd93d0fb527ef57d821)]


<a name="0.1.8"></a>
## 0.1.8 (2026-09-17)

### Added

- ✨ Add home page section preferences ([#1392](https://github.com/stumpapp/stump/issues/1392)) [[752b325](https://github.com/stumpapp/stump/commit/752b3256178ad3805cfe63efb2d5d2de0dbfed4a)]
- 👷‍♂️ Desktop CI builds ([#534](https://github.com/stumpapp/stump/issues/534)) [[4aa0405](https://github.com/stumpapp/stump/commit/4aa0405f4ce9fd3a9035b9682882c6fd39c77ca0)]
- ✨ Replace history for image-based reading ([#1402](https://github.com/stumpapp/stump/issues/1402)) [[3672c8f](https://github.com/stumpapp/stump/commit/3672c8f6ddbd95ccbec8a8258ef955a761f63c2c)]
- ✨ Add sorting by publication year in book table view ([#1403](https://github.com/stumpapp/stump/issues/1403)) [[0b17555](https://github.com/stumpapp/stump/commit/0b17555cd2a475f724c69c34e76a87152ac8bf7d)]
- ✨ Persist browser ordering preferences ([#1376](https://github.com/stumpapp/stump/issues/1376)) [[ec7e057](https://github.com/stumpapp/stump/commit/ec7e05739fa39fb568d0ded3dce08e2530c5b63b)]
- ✨ Highlight current library while browsing series and books ([#1379](https://github.com/stumpapp/stump/issues/1379)) [[1e81b8c](https://github.com/stumpapp/stump/commit/1e81b8cc48c783003a05905b15b48810101ce55a)]
- ✨ (expo): Local URL fallback and auto-switching ([#1355](https://github.com/stumpapp/stump/issues/1355)) [[e29c5e9](https://github.com/stumpapp/stump/commit/e29c5e9fab44c30f507399827f29033753ae3f4e)]
- ✨ Proper oneshots support ([#1375](https://github.com/stumpapp/stump/issues/1375)) [[b70954e](https://github.com/stumpapp/stump/commit/b70954e5973a334b229ef3aaec3accdf4e1f2459)]
- ✅ Fix failing test and suppress some noise [[0223513](https://github.com/stumpapp/stump/commit/022351306b66a5363e27f6744dea25d9a2c4fff2)]

### Changed

- ♻️ Reorganize core crate ([#1424](https://github.com/stumpapp/stump/issues/1424)) [[1b90b70](https://github.com/stumpapp/stump/commit/1b90b704efa3ff0629c35376220a9e287f4f5dfe)]
- ⚡ Add bundle chunking and lazy-loading optimizations ([#1193](https://github.com/stumpapp/stump/issues/1193)) [[0676f3e](https://github.com/stumpapp/stump/commit/0676f3ec146b103c10bb236f78f1bfbda7657dc7)]
- ♻️ Refactor config layering system ([#1417](https://github.com/stumpapp/stump/issues/1417)) [[52f82cd](https://github.com/stumpapp/stump/commit/52f82cd45eaeb7a21e9c930489ddebfd7a8143da)]
- ♻️ Improve web and mobile readium interop ([#1404](https://github.com/stumpapp/stump/issues/1404)) [[312a54d](https://github.com/stumpapp/stump/commit/312a54d463a3886087dd195c8a80817a197176b8)]
- ♻️ Support nested oneshot folders and attempt oneshot conversions ([#1412](https://github.com/stumpapp/stump/issues/1412)) [[aac170e](https://github.com/stumpapp/stump/commit/aac170ece249ffc6e96ed02fd6c768b43265d5de)]
- ♻️ Improve epub thumbnail selection algorithm ([#1391](https://github.com/stumpapp/stump/issues/1391)) [[0d44321](https://github.com/stumpapp/stump/commit/0d44321a1247352d583c3e17ed0bd3157e90c049)]
- 💄 Small UI-focused changes for web app ([#1399](https://github.com/stumpapp/stump/issues/1399)) [[f2f3c54](https://github.com/stumpapp/stump/commit/f2f3c546a59d55d66eb608893389a7c74fd8d2ac)]
- ⬆️ Fix vulnerabilities and upgrade &#x60;react-router&#x60; ([#1400](https://github.com/stumpapp/stump/issues/1400)) [[610bc4b](https://github.com/stumpapp/stump/commit/610bc4b0cb33a98ffdd55f2a9b3dcdf36e66ee0b)]
- 💄 Make three-dot book menu match Download button height ([#1396](https://github.com/stumpapp/stump/issues/1396)) [[ce6f0a6](https://github.com/stumpapp/stump/commit/ce6f0a6fb319d9491ead127413ad3e687f614911)]
- ⬆️ Bump eslint-plugin-react-hooks from 7.0.1 to 7.1.1 ([#1364](https://github.com/stumpapp/stump/issues/1364)) [[5e18a0b](https://github.com/stumpapp/stump/commit/5e18a0bb86421cc0fccddcb2bd42479a51c4fcda)]
- ⬆️ Bump dorny/paths-filter from 4.0.2 to 4.0.3 ([#1371](https://github.com/stumpapp/stump/issues/1371)) [[bb9077e](https://github.com/stumpapp/stump/commit/bb9077e545b4aa6c284e2e7922ea2444b1635575)]
- 🚨 Suppress react-hooks/ref lint in AppLayout [[120c66a](https://github.com/stumpapp/stump/commit/120c66acdf8e36b9bf9aa8e304fd35e0f05f4b23)]
- ⬆️ Bump cachix/install-nix-action from 31.11.0 to 31.11.1 ([#1372](https://github.com/stumpapp/stump/issues/1372)) [[14078f9](https://github.com/stumpapp/stump/commit/14078f9446326f3c6220969356f4b552521b4732)]
- ⬆️ Bump tsx from 4.21.0 to 4.23.12 ([#1367](https://github.com/stumpapp/stump/issues/1367)) [[3d2c739](https://github.com/stumpapp/stump/commit/3d2c7395a052d20537a558c26b6f2b0b31b9808e)]
- ⬆️ Bump qs and @types/qs ([#1362](https://github.com/stumpapp/stump/issues/1362)) [[b180e97](https://github.com/stumpapp/stump/commit/b180e97c29230529ea43c400e756dfebbe0d9735)]

### Fixed

- 🐛 Fix stale thumbnail caching ([#1380](https://github.com/stumpapp/stump/issues/1380)) [[9555719](https://github.com/stumpapp/stump/commit/95557197f50acecc47485f9d097be2bb98bbec9d)]
- 🐛 Fix  routing in path constants [[a9e43e5](https://github.com/stumpapp/stump/commit/a9e43e5fbafee16e32bf0c753d58592a98dd1e02)]
- 🐛 Fix metadata panel collapsing after Edit -&gt; Save on files with no metadata ([#1410](https://github.com/stumpapp/stump/issues/1410)) [[0fa991a](https://github.com/stumpapp/stump/commit/0fa991afb9d8cfc83bf72f88dc8774e69db091e3)]
- 🐛 Fix panic during failed metadata upsert ([#1408](https://github.com/stumpapp/stump/issues/1408)) [[c9a4135](https://github.com/stumpapp/stump/commit/c9a4135e227ed4678083e9ea9f8f34a189062b37)]
- ✏️ Fix other typos [[c784afe](https://github.com/stumpapp/stump/commit/c784afeae314a293c5ff4a525513a7a0f98c84d5)]
- ✏️ Contiribute -&gt; Contribute [[3aec0c2](https://github.com/stumpapp/stump/commit/3aec0c2fdcab2c600b75c9c79a969db96e92dcbf)]
- 💚 Fix CVE workflow file ([#1398](https://github.com/stumpapp/stump/issues/1398)) [[e780826](https://github.com/stumpapp/stump/commit/e780826ed1173dfd578d790a335b5e4873a34711)]
- 🐛 (expo) Fix local URL auto-switching ([#1389](https://github.com/stumpapp/stump/issues/1389)) [[d4d1caa](https://github.com/stumpapp/stump/commit/d4d1caa385caccae2b690353ed20253108bfc530)]

### Miscellaneous

- 🌐 Update German translation [[a38162e](https://github.com/stumpapp/stump/commit/a38162e14faffc53dc0650591ddc39d1bb6229bb)]
- 🌐 Update German translation [[b8f8118](https://github.com/stumpapp/stump/commit/b8f8118d8cb14290569ec1bb74075013ff5f2b69)]
- 🌐 Update Spanish translation [[c008b22](https://github.com/stumpapp/stump/commit/c008b220f31fab1cc3c06fa131c4768fced59f54)]
- 🌐 Update Korean translation [[8d109c3](https://github.com/stumpapp/stump/commit/8d109c3653791291ca00f386465927023b12dcff)]
- 🌐 Update German translation [[6021593](https://github.com/stumpapp/stump/commit/602159378053bed9f48e00c4be68dff50ea3dacc)]
- 🌐 Update Chinese (Simplified Han script) translation [[cb845a9](https://github.com/stumpapp/stump/commit/cb845a9803ded68599dda232ef58838b3e2ac3bc)]
- 🌐 Update English (United Kingdom) translation [[2a27dae](https://github.com/stumpapp/stump/commit/2a27dae36d1576f46835796459e3fdd048e57001)]
- 🌐 Update English translation [[5eb7436](https://github.com/stumpapp/stump/commit/5eb743637c496b7bd59e686c8ce81a15ed379b32)]
- 🔀 Merge pull request [#1401](https://github.com/stumpapp/stump/issues/1401) from stumpapp/weblate-stump-stump [[f628f0e](https://github.com/stumpapp/stump/commit/f628f0e4faa5821f310429011b8d18ad0aad0aed)]
- 🩹 Fix smart list &#x60;NOT&#x60; filter and series &#x60;ageRating&#x60; filter ([#1411](https://github.com/stumpapp/stump/issues/1411)) [[5290906](https://github.com/stumpapp/stump/commit/5290906046e3edcecd951c1228ad83b2559300d0)]
- 📝 Update stale documentation links ([#1409](https://github.com/stumpapp/stump/issues/1409)) [[c1f0673](https://github.com/stumpapp/stump/commit/c1f06730e28be394c15fd0904a98757763979527)]
- 🔀 Merge remote-tracking branch &#x27;origin/main&#x27; into nightly [[b05e837](https://github.com/stumpapp/stump/commit/b05e8372b1fffe9919ce34a5b6b2862353de6ca0)]
- 🌐 localize basic media filters ([#1386](https://github.com/stumpapp/stump/issues/1386)) [[ce9270a](https://github.com/stumpapp/stump/commit/ce9270ae41ec98de37f7b61441d427eaa6083ed0)]
- 🌐 Update Korean translation [[b0e51bb](https://github.com/stumpapp/stump/commit/b0e51bb206e490b18bc13875b4b969e42243f137)]
- 🌐 Update German translation [[7e9dc66](https://github.com/stumpapp/stump/commit/7e9dc66a17d90fe4585062027fc9ff7aecca7006)]
- 🌐 Update Bosnian translation [[fd4d8cc](https://github.com/stumpapp/stump/commit/fd4d8cc3ff1f2b863a41a9bcd93b8c313a4ea898)]
- 🌐 Update Swedish translation [[0149f0f](https://github.com/stumpapp/stump/commit/0149f0fda91ffb59a1dc9dae08b89b5162f2767c)]
- 🔀 Merge pull request [#1394](https://github.com/stumpapp/stump/issues/1394) from stumpapp/weblate-stump-stump [[c33a506](https://github.com/stumpapp/stump/commit/c33a506de0cd756c89c8049b48ab9e334e91a9f8)]
- 🩹 Fix a few different oneshot issues ([#1397](https://github.com/stumpapp/stump/issues/1397)) [[bc2ba99](https://github.com/stumpapp/stump/commit/bc2ba99d63e918269163288bdb497d34fcf516d6)]
- 🌐 Update Hungarian locale to use native name ([#1395](https://github.com/stumpapp/stump/issues/1395)) [[2f1fa83](https://github.com/stumpapp/stump/commit/2f1fa835b077d0ddb9f35ed19b4f6e82eb34b62d)]
- 📝 Update docs for local network info [[92cd1fd](https://github.com/stumpapp/stump/commit/92cd1fd5ce4d1202b984d53d2a7f2f539b8009ff)]
- 🌐 localize image reader footer navigation ([#1385](https://github.com/stumpapp/stump/issues/1385)) [[691eefe](https://github.com/stumpapp/stump/commit/691eefe4ad691a7fcb2c8c701868f2070ac8b6dd)]
- 🩹 (expo) Fix widget link URL [[49b0c54](https://github.com/stumpapp/stump/commit/49b0c543e9bf16154dad4749b9186786a8ffdaeb)]
- 🩹 Fix repeated EPUB font size and line height adjustments ([#1393](https://github.com/stumpapp/stump/issues/1393)) [[bf3adc8](https://github.com/stumpapp/stump/commit/bf3adc8977762341e6b59ba51880f3724c3cbada)]
- 🌐 Add Bosnian locale as option ([#1390](https://github.com/stumpapp/stump/issues/1390)) [[e094402](https://github.com/stumpapp/stump/commit/e09440218091d2739909caead4233099ba466da0)]
- 🌐 Update German translation [[472d0bb](https://github.com/stumpapp/stump/commit/472d0bb493bdbaf5c013bd86dac3b6ba877a6db3)]
- 🌐 Update Korean translation [[69e1c9c](https://github.com/stumpapp/stump/commit/69e1c9c25691174b2cf65aab2064b52b4c767c02)]
- 🌐 Update Bosnian translation [[ffd2893](https://github.com/stumpapp/stump/commit/ffd2893fef73b0e4ead4cb8b8cac44fe0d48e030)]
- 🌐 Update Korean translation [[48f1345](https://github.com/stumpapp/stump/commit/48f1345356bbb4f31e7f8aa067662b9f9074b30b)]
- 🌐 Update Bosnian translation [[50dcb09](https://github.com/stumpapp/stump/commit/50dcb09f0c66e46f2427c26ab06d7ce0ded41bc1)]
- 🌐 Update Portuguese (Brazil) translation [[065642f](https://github.com/stumpapp/stump/commit/065642f855ec3690173689c949b4060b86aef54a)]
- 🔀 Merge pull request [#1387](https://github.com/stumpapp/stump/issues/1387) from stumpapp/weblate-stump-stump [[117a7ea](https://github.com/stumpapp/stump/commit/117a7ea7c2638d20c75a49ed4ec871b96e0ed3cb)]
- 🌐 localize image reader header controls ([#1384](https://github.com/stumpapp/stump/issues/1384)) [[e134af1](https://github.com/stumpapp/stump/commit/e134af1755538ca285ff721cb974e015d2a1b122)]
- 🩹 (expo,android): Fix image reader settings sheet [[8e74285](https://github.com/stumpapp/stump/commit/8e74285e9f7bbe7656ab9cd2633ea6e17faf7f71)]
- 🩹 (expo): Add missing press handler for ssid button in form [[75ad2cb](https://github.com/stumpapp/stump/commit/75ad2cbaedf72fa52aaddb24556dd4bd018d29dc)]
- 🌐 Update Bosnian translation [[90790c0](https://github.com/stumpapp/stump/commit/90790c0c76b4b20ef7b3b3b976f6bc6266cbe30a)]
- 🌐 Add Bosnian translation [[2165bcb](https://github.com/stumpapp/stump/commit/2165bcbe35990bb26e8f0b0fffc99825951e60eb)]
- 🌐 Update Chinese (Simplified Han script) translation [[4699f61](https://github.com/stumpapp/stump/commit/4699f6112b3106a362a46b107927de0b5db114a3)]
- 🌐 Update German translation [[bd2b62f](https://github.com/stumpapp/stump/commit/bd2b62f259c293cf3a5fbfb51b991274ed5a2257)]
- 🌐 Update English (United Kingdom) translation [[450d9fa](https://github.com/stumpapp/stump/commit/450d9fabbeeb17292b61c4115268dd1381b768e6)]
- 🌐 localize image reader settings ([#1383](https://github.com/stumpapp/stump/issues/1383)) [[20f2a91](https://github.com/stumpapp/stump/commit/20f2a914c846a58f1888ba5334042a30db1c7025)]
- 🔀 Merge pull request [#1374](https://github.com/stumpapp/stump/issues/1374) from stumpapp/weblate-stump-stump [[ffd50a1](https://github.com/stumpapp/stump/commit/ffd50a14802428fa5ac10eb5a9f9ca36c93881d8)]
- 🔀 Merge remote-tracking branch &#x27;origin/main&#x27; into nightly [[e1939ff](https://github.com/stumpapp/stump/commit/e1939ffac99111193814b23e8d0dd61a4f299c1c)]
- 🌐 Update English (United Kingdom) translation [[6770014](https://github.com/stumpapp/stump/commit/6770014bee07ff9064b83f23c3036d926504ca03)]
-  Merge remote-tracking branch &#x27;origin/nightly&#x27; into nightly [[4be511e](https://github.com/stumpapp/stump/commit/4be511ec7bb96875e351cf297f18229ef95cad4f)]
- 🔀 Merge pull request [#1361](https://github.com/stumpapp/stump/issues/1361) from stumpapp/weblate-stump-stump [[37fdb7d](https://github.com/stumpapp/stump/commit/37fdb7d7340894a777c40d685d5262becceae007)]
- 🌐 Update translations ([#1354](https://github.com/stumpapp/stump/issues/1354)) [[3501fdd](https://github.com/stumpapp/stump/commit/3501fddd12bae1103a68770c041f128afc9b9125)]
- 🌐 Update Spanish translation [[90fb4b3](https://github.com/stumpapp/stump/commit/90fb4b3288e60ce38d327cfeed395786865ef15c)]
- 🌐 Update Chinese (Simplified Han script) translation [[6c796ff](https://github.com/stumpapp/stump/commit/6c796ffdc8d619cfe66b5673247ca11c5b540dd3)]
- 🌐 Update Chinese (Simplified Han script) translation [[6783cd6](https://github.com/stumpapp/stump/commit/6783cd6e6cd4e4e3ab44f3ea8aea2ef6e4c6f672)]
- 🌐 Update German translation [[3dad130](https://github.com/stumpapp/stump/commit/3dad13031fa718ad352a7a50f84bb3dfb9733fb9)]


<a name="0.1.7"></a>
## 0.1.7 (2026-08-30)

### Added

- ✨ Support epub streaming and Readium web ([#1288](https://github.com/stumpapp/stump/issues/1288)) [[e952771](https://github.com/stumpapp/stump/commit/e9527716781e4573504fd70a4078a2bad7c4de4c)]
- 🔊 Add logs for stubbed routes in Kobo sync and additional resources during init ([#1338](https://github.com/stumpapp/stump/issues/1338)) [[fc08127](https://github.com/stumpapp/stump/commit/fc081276fa11dd63da1c2de8a9e0969f05e55125)]
- ✨ (expo) Ephemeral reading timer and improved conflict resolution ([#1329](https://github.com/stumpapp/stump/issues/1329)) [[e5b163c](https://github.com/stumpapp/stump/commit/e5b163c03a6a54c2f0dca412f3a1c3f94e54f8e0)]
- ✨ Add &#x60;go to page&#x60; function for image reader ([#1294](https://github.com/stumpapp/stump/issues/1294)) [[310bf39](https://github.com/stumpapp/stump/commit/310bf39a25f48af39260309d88c735676045b422)]
- ✨ (expo): Add &#x60;Continue Reading&#x60; iOS widgets ([#1317](https://github.com/stumpapp/stump/issues/1317)) [[eea9b0e](https://github.com/stumpapp/stump/commit/eea9b0ecfaaa36df61b888edcbe157371de816b1)]
- ✨ PostgreSQL support ([#1191](https://github.com/stumpapp/stump/issues/1191)) [[5153d36](https://github.com/stumpapp/stump/commit/5153d363b4ff036095b8dac27bac080977b0565f)]
- ✨ Comic vine metadata provider ([#1169](https://github.com/stumpapp/stump/issues/1169)) [[3a75a88](https://github.com/stumpapp/stump/commit/3a75a88306fe6a1688c414dcc4143c8dd8e005c8)]

### Changed

- ⬆️ Upgrade node ([#1357](https://github.com/stumpapp/stump/issues/1357)) [[f2d3c65](https://github.com/stumpapp/stump/commit/f2d3c6502e7de594eb9d25b75ce4338615008780)]
- 💄 (expo): Refresh server cards ([#1335](https://github.com/stumpapp/stump/issues/1335)) [[2a728c8](https://github.com/stumpapp/stump/commit/2a728c85ea3d00f6b75b8316180c9f71aac9502e)]
- ⬆️ Update flake inputs for Rust 1.97.1 ([#1321](https://github.com/stumpapp/stump/issues/1321)) [[a513e48](https://github.com/stumpapp/stump/commit/a513e48b6a5cf0aeb1bbabf87790c344d4e5e1eb)]
- ⬆️ Update Rust to &#x60;1.97.1&#x60; ([#1319](https://github.com/stumpapp/stump/issues/1319)) [[4d50117](https://github.com/stumpapp/stump/commit/4d5011731ffb98e1f326b2d8da8521aa53a87d31)]
- ⬆️ Bump fast-xml-parser from 5.8.0 to 5.10.1 ([#1246](https://github.com/stumpapp/stump/issues/1246)) [[39822a1](https://github.com/stumpapp/stump/commit/39822a163ed22e91e9cf3d10fb74dd78d1f37e41)]
- ⬆️ Bump @radix-ui/react-hover-card from 1.1.15 to 1.1.23 ([#1308](https://github.com/stumpapp/stump/issues/1308)) [[c215e09](https://github.com/stumpapp/stump/commit/c215e09cf6600f252d207cce4148b0e923cadd84)]
- ⬆️ Bump @radix-ui/react-select from 2.2.6 to 2.3.7 ([#1302](https://github.com/stumpapp/stump/issues/1302)) [[d1866bf](https://github.com/stumpapp/stump/commit/d1866bf5f7a97f095fba95398ad394b9a086dcd3)]
- ⬆️ Bump dorny/paths-filter from 4.0.1 to 4.0.2 ([#1309](https://github.com/stumpapp/stump/issues/1309)) [[3cd6a32](https://github.com/stumpapp/stump/commit/3cd6a32e7615f2b20285672f47a9fcdd5ec0d113)]
- ⬆️ Bump cachix/install-nix-action from 31.10.6 to 31.11.0 ([#1311](https://github.com/stumpapp/stump/issues/1311)) [[5c7f6ed](https://github.com/stumpapp/stump/commit/5c7f6ed32651fe838644a4caa2010a1c33563050)]
- ⬆️ Bump jest-environment-jsdom from 29.7.0 to 30.4.1 ([#1306](https://github.com/stumpapp/stump/issues/1306)) [[46fbe90](https://github.com/stumpapp/stump/commit/46fbe9064f2eda6a828b9decd30d5b64514d1bfe)]
- ⬆️ Bump @rn-primitives/tooltip from 1.1.0 to 1.5.2 ([#1303](https://github.com/stumpapp/stump/issues/1303)) [[2157660](https://github.com/stumpapp/stump/commit/2157660affba86ba38a5470de9ac8281f0c0e871)]
- ⬆️ Bump actions/checkout from 6.0.2 to 7.0.1 ([#1310](https://github.com/stumpapp/stump/issues/1310)) [[ed30be6](https://github.com/stumpapp/stump/commit/ed30be6598ac5817af06901ce74b1b339a79b4e4)]
- ⬆️ Bump actions/setup-node from 6.4.0 to 7.0.0 ([#1312](https://github.com/stumpapp/stump/issues/1312)) [[fe6df31](https://github.com/stumpapp/stump/commit/fe6df31d1e519435deb82aa4de4860c0af350c8e)]

### Fixed

- 🐛 Fix permissions-related error on user management page ([#1344](https://github.com/stumpapp/stump/issues/1344)) [[0417124](https://github.com/stumpapp/stump/commit/0417124838e11f2a5eb88e3c295fb60eba521484)]
- 🐛 (expo): Fix infinite loop from avatar pull operation ([#1340](https://github.com/stumpapp/stump/issues/1340)) [[406f961](https://github.com/stumpapp/stump/commit/406f96139eded966e77426b05b3be8580e711c51)]
- 🐛 Fix dropped &#x60;JobScheduler&#x60; [[b0e2a0c](https://github.com/stumpapp/stump/commit/b0e2a0ccecc2e63ae5fc7e36c19cdbdb43cdfd7d)]

### Security

- 🔒 Scope author queries to user-visible books [[1432107](https://github.com/stumpapp/stump/commit/14321074173287fbf70216450ed02bb2eb96e82f)]

### Miscellaneous

-  Merge pull request [#1359](https://github.com/stumpapp/stump/issues/1359) from stumpapp/fix-api-key-modal [[36fe0c6](https://github.com/stumpapp/stump/commit/36fe0c6e61fe310b4cd9b2eb7d728b353218a5f2)]
- 🩹 Fix responsive sizing for created API key modal [[6c27e67](https://github.com/stumpapp/stump/commit/6c27e67316058aa5fdeafac5e4c5fb29c898ae22)]
- 🩹 Wrap PDFium singleton in mutex ([#1356](https://github.com/stumpapp/stump/issues/1356)) [[613d9c4](https://github.com/stumpapp/stump/commit/613d9c479869033f33e4b3a785c08b85bef9e4c2)]
- 🌐 localize image reader controls ([#1349](https://github.com/stumpapp/stump/issues/1349)) [[af026d7](https://github.com/stumpapp/stump/commit/af026d71efa5bc956508ef431f1baca06b891bf2)]
- 🩺 Add basic healthcheck ([#1352](https://github.com/stumpapp/stump/issues/1352)) [[4efa5b0](https://github.com/stumpapp/stump/commit/4efa5b0f6b56b3beff9415db3a055ebd282588f2)]
- 🌐 Update Spanish translation ([#1350](https://github.com/stumpapp/stump/issues/1350)) [[3d8b546](https://github.com/stumpapp/stump/commit/3d8b5466d344d909884c38e1e7aff0cc4fe59565)]
- 🌐 localize thumbnail selectors ([#1347](https://github.com/stumpapp/stump/issues/1347)) [[f54d6f5](https://github.com/stumpapp/stump/commit/f54d6f56a67524c01bde01288cbefa5a0a7fa994)]
- 📝 Clarify OPDS URLs in docs [[51088f9](https://github.com/stumpapp/stump/commit/51088f9d579c7886c634a1cbe0d528af7acf665a)]
- 🩹 (expo): Fix lingering epubcfi references ([#1345](https://github.com/stumpapp/stump/issues/1345)) [[3a226b5](https://github.com/stumpapp/stump/commit/3a226b59e3dd4ad251199e08f9b494e229a63f4b)]
- 🌐 localize the error fallback [[faad6bd](https://github.com/stumpapp/stump/commit/faad6bd56b751de9550acf90a9844d69c74b6627)]
- 📝 Fix dead link in docs [[3d04a05](https://github.com/stumpapp/stump/commit/3d04a0596121b1805fd87959c72f4cfaf9f7277e)]
- 🌐 Update German translation [[8f6327a](https://github.com/stumpapp/stump/commit/8f6327ac59814b7d738c475da10ce4f5317d21d0)]
- 🌐 Update Chinese (Simplified Han script) translation [[9116b04](https://github.com/stumpapp/stump/commit/9116b04f1565275fbe005e56b981905c8027cc44)]
- 📝 Add troubleshooting section for missing covers [[ada2871](https://github.com/stumpapp/stump/commit/ada2871d9199f23a62f78598ed983020049e3436)]
- 🌐 Update German translation [[1c87fa0](https://github.com/stumpapp/stump/commit/1c87fa0ea30918fe7a32726a3651ba0d5201edb9)]
- 🌐 Update Spanish translation [[b864df6](https://github.com/stumpapp/stump/commit/b864df6b690f72e87920f939ff50105d98049fa6)]
- 🌐 Switch to Weblate ([#1333](https://github.com/stumpapp/stump/issues/1333)) [[5df4b1f](https://github.com/stumpapp/stump/commit/5df4b1f5141b358393f6885d01bbfe98064c722a)]
- 📝 Improve discoverability of mobile app price in docs ([#1326](https://github.com/stumpapp/stump/issues/1326)) [[05a3d90](https://github.com/stumpapp/stump/commit/05a3d907187d642bd249a6a927efa049854116c1)]
- 🩹 (expo): Invalidate more queries after book progression mutation [[4053276](https://github.com/stumpapp/stump/commit/4053276fdda33d24ef9d6f739b248993715ee0be)]
- 🩹 (expo): Fix style regression for completed books [[09519eb](https://github.com/stumpapp/stump/commit/09519eb209151bb448fdb50012c45442148d968e)]
- 🩹 Add no-store to error responses [[7d60e13](https://github.com/stumpapp/stump/commit/7d60e137c9eea568b4f08dfd500ff1dde90c1248)]
- 🩹 Fix edge-case string filters with wildcards [[7b132e5](https://github.com/stumpapp/stump/commit/7b132e525702c10616965f2cec1d8532c80cd6f8)]
- 🌐 Update translations ([#1320](https://github.com/stumpapp/stump/issues/1320)) [[2dd0a1b](https://github.com/stumpapp/stump/commit/2dd0a1b413ffc6fce15c12ce893c0b139bfb4f61)]
- 🌐 Update translations ([#1316](https://github.com/stumpapp/stump/issues/1316)) [[4e76739](https://github.com/stumpapp/stump/commit/4e76739bb670bfecea590d67c414f6ddb699cf9d)]
- 📝 Update attributions in README.md [[3816457](https://github.com/stumpapp/stump/commit/3816457c9d90daf169e5d0ae7bb0020415a80486)]
- 🔀 Merge remote-tracking branch &#x27;origin/main&#x27; into nightly [[5850c41](https://github.com/stumpapp/stump/commit/5850c417e45a4a38e64bce951df0ae9306169e2c)]
- 🌐 Update translations ([#1313](https://github.com/stumpapp/stump/issues/1313)) [[6daf69d](https://github.com/stumpapp/stump/commit/6daf69d72fceadb86f114e84bacf6f4528cf9e10)]


<a name="0.1.6"></a>
## 0.1.6 (2026-08-01)

### Added

- ✨ /💄 (expo): Accent hue picker ([#1293](https://github.com/stumpapp/stump/issues/1293)) [[6f6979a](https://github.com/stumpapp/stump/commit/6f6979aef0a07c4bcf6b3959797a9a256087a50b)]

### Changed

- ⬆️ (expo): Upgrade to expo SDK 56 ([#1300](https://github.com/stumpapp/stump/issues/1300)) [[ce4723e](https://github.com/stumpapp/stump/commit/ce4723ee952f62884605b5bfd0217234897024a6)]
- ♻️ Refactor PDF processing code to align with PDFium thread-safety and rendering best practices ([#1209](https://github.com/stumpapp/stump/issues/1209)) [[2c2655c](https://github.com/stumpapp/stump/commit/2c2655ce408233ed40c2a0015334082c44532dc3)]
- ⬆️ Bump @tanstack/react-query from 5.90.12 to 5.101.0 ([#1242](https://github.com/stumpapp/stump/issues/1242)) [[c496517](https://github.com/stumpapp/stump/commit/c496517b8321f6472b48b9491969af787bd5465f)]
- ⬆️ Bump fumadocs-ui from 16.8.11 to 16.10.3 ([#1244](https://github.com/stumpapp/stump/issues/1244)) [[144ef39](https://github.com/stumpapp/stump/commit/144ef39a2c3e75b5f69b922fdfe2d27ddd681de0)]
- ⬆️ Bump @tailwindcss/typography from 0.5.19 to 0.5.20 ([#1249](https://github.com/stumpapp/stump/issues/1249)) [[af6d9dc](https://github.com/stumpapp/stump/commit/af6d9dcde9043e5d998c3a9d6d21dfd900ed7753)]

### Fixed

- 🐛 Fix kobo unauthroized error regression ([#1296](https://github.com/stumpapp/stump/issues/1296)) [[5394cdc](https://github.com/stumpapp/stump/commit/5394cdc906862a388dd4b163bb5a8d6f96f5fe3a)]
- 🐛 Fix &#x60;ambiguous column name&#x60; error for &#x60;keep_reading&#x60; query ([#1297](https://github.com/stumpapp/stump/issues/1297)) [[ed5434d](https://github.com/stumpapp/stump/commit/ed5434d89f52c69365952a61bf10220a1a784c63)]
- 🐛 Fix age restriction missing join ([#1291](https://github.com/stumpapp/stump/issues/1291)) [[c759318](https://github.com/stumpapp/stump/commit/c759318cd28c1b060fc6dd89e3aa61028a2adb74)]
- 🐛 Fix multiple job scheduler issues ([#1281](https://github.com/stumpapp/stump/issues/1281)) [[05db295](https://github.com/stumpapp/stump/commit/05db295486db69d53e577be5798abc9c14cd92a3)]
- 🐛 Fix data loss during RAR-to-ZIP conversion ([#1286](https://github.com/stumpapp/stump/issues/1286)) [[b301dd1](https://github.com/stumpapp/stump/commit/b301dd1ff851240df63d64e53a6f24512e3bdd98)]
- 🐛 Fix 500 error for KOReader progression fetch ([#1280](https://github.com/stumpapp/stump/issues/1280)) [[083972b](https://github.com/stumpapp/stump/commit/083972b0ee25f6d2523a833213bd3ad4d413c0d0)]
- 🐛 Fix fragile OIDC migration ([#1256](https://github.com/stumpapp/stump/issues/1256)) [[e95b921](https://github.com/stumpapp/stump/commit/e95b9218149f3597e809d8581d12088571f5e366)]
- 🐛 (expo): Fix small collection of minor bugs ([#1252](https://github.com/stumpapp/stump/issues/1252)) [[a2ad96a](https://github.com/stumpapp/stump/commit/a2ad96ac8562f5314e9f67d6ace303a51c4f38b5)]
- 🐛 (expo): Fix language key in epub reader menu ([#1251](https://github.com/stumpapp/stump/issues/1251)) [[dc0249d](https://github.com/stumpapp/stump/commit/dc0249d8bdc9b8410eeb4730fc9bba1330a5ef13)]

### Miscellaneous

- 🔨 Update release scripts ([#1314](https://github.com/stumpapp/stump/issues/1314)) [[588814a](https://github.com/stumpapp/stump/commit/588814a561a7415d44b9971e676c5d5720440fc0)]
- 🌐 Update translations ([#1282](https://github.com/stumpapp/stump/issues/1282)) [[71c22c0](https://github.com/stumpapp/stump/commit/71c22c0b4c5701f8b49cf090849d2776e4758e3c)]
- 🩹 Auto-append port for non-IP origins ([#1292](https://github.com/stumpapp/stump/issues/1292)) [[0cb1e26](https://github.com/stumpapp/stump/commit/0cb1e26b4e2c09e1b1c0be161dd0eca6e05fdf1e)]
- 📝 Add justRead to OPDS 1.2 tested clients ([#1295](https://github.com/stumpapp/stump/issues/1295)) [[9d645c7](https://github.com/stumpapp/stump/commit/9d645c7060269cf89bc9fcb2193c105a1da2d245)]
-  Merge remote-tracking branch &#x27;origin/main&#x27; into nightly [[34c572d](https://github.com/stumpapp/stump/commit/34c572d7ec554e8e298d19f3bd17757555c9dd3d)]
-  feat(metadata): manual per-book metadata search and apply ([#1277](https://github.com/stumpapp/stump/issues/1277)) [[03a5303](https://github.com/stumpapp/stump/commit/03a530397540df3dad2724917f272820a4a62000)]
- 📝 Fix references to &quot;Windows Service&quot; in the documentation ([#1289](https://github.com/stumpapp/stump/issues/1289)) [[7ee0b1d](https://github.com/stumpapp/stump/commit/7ee0b1d03055675f8c8bf8dd0e472d9c2ea19fb0)]
- 🔨 Remove unused cargo command in &#x60;yarn run setup&#x60; ([#1283](https://github.com/stumpapp/stump/issues/1283)) [[d132edd](https://github.com/stumpapp/stump/commit/d132edd71684571d95e8d2bc0cbbdda0aacb1160)]
- 🌐 improve Korean preferences translations ([#1264](https://github.com/stumpapp/stump/issues/1264)) [[6559c91](https://github.com/stumpapp/stump/commit/6559c91afccf05e284bfc11ef4552707d1e7c92c)]
- 📝 Update contributing and PR template files [[295bf49](https://github.com/stumpapp/stump/commit/295bf4974c684e797933f5291dd3419f8676e7e0)]
- 🌐 Update translations ([#1257](https://github.com/stumpapp/stump/issues/1257)) [[56bb3f7](https://github.com/stumpapp/stump/commit/56bb3f7b2ac4d1320ff11e1e51c3fb18ec3c2c34)]
- 🌐 Update translations ([#1239](https://github.com/stumpapp/stump/issues/1239)) [[f2bbafa](https://github.com/stumpapp/stump/commit/f2bbafae9d7a7f8075ca7658a8096ef1e19e73dd)]


<a name="0.1.5"></a>
## 0.1.5 (2026-06-19)

### Added

- ✨ Add series completion button to dropdown menu on series page ([#1227](https://github.com/stumpapp/stump/issues/1227)) [[1d141c2](https://github.com/stumpapp/stump/commit/1d141c2e6b776a42b36547936314b4d5fb9a5af4)]
- ✨ Allow to configure the ip address stump listens on ([#1189](https://github.com/stumpapp/stump/issues/1189)) [[5f6a7b9](https://github.com/stumpapp/stump/commit/5f6a7b924934baf35eb2783016f849865874e58c)]

### Changed

- ⬇️ (expo): Downgrade &#x60;expo-symbols&#x60; to align with SDK 55 [[1bb473f](https://github.com/stumpapp/stump/commit/1bb473f5c9f68f20b7235971bcc264a0510d2fbc)]
- ♻️ Refresh library and series layouts ([#1233](https://github.com/stumpapp/stump/issues/1233)) [[7c979b4](https://github.com/stumpapp/stump/commit/7c979b44580608cf3579b48d339518c701f424a6)]
- ♻️ Config generator maintenance ([#1235](https://github.com/stumpapp/stump/issues/1235)) [[4edc285](https://github.com/stumpapp/stump/commit/4edc285043aee331e1ac60b23e1462a8da74ecfa)]
- 💄 (expo): Update DownloadRowItem selection animation ([#1234](https://github.com/stumpapp/stump/issues/1234)) [[0c646bc](https://github.com/stumpapp/stump/commit/0c646bcbe1b4fced636e3d4376ac6cd75bb02e2a)]
- 💄 Improve roundness preference styles ([#1217](https://github.com/stumpapp/stump/issues/1217)) [[cdcf013](https://github.com/stumpapp/stump/commit/cdcf0136980f3c58203046b9c6428aab3aab8dd7)]
- 💄 (expo): epub reader menu button and toc update ([#1226](https://github.com/stumpapp/stump/issues/1226)) [[b8897ae](https://github.com/stumpapp/stump/commit/b8897ae3ebcd6efa5d8f3b516fd9da94aa2c9573)]
- ⚡ Improve scanner efficiency and fix exploding PIDs ([#1211](https://github.com/stumpapp/stump/issues/1211)) [[36aa85f](https://github.com/stumpapp/stump/commit/36aa85f87e6da10cfa65e2bf93b8f63eb92f7e06)]
- ⬆️ Bump reqwest from 0.12.23 to 0.13.4 ([#1218](https://github.com/stumpapp/stump/issues/1218)) [[704a731](https://github.com/stumpapp/stump/commit/704a731c5f2ee5c7d82379f724496eb4768ef0f0)]
- ⬆️ Bump cachix/install-nix-action ([#1207](https://github.com/stumpapp/stump/issues/1207)) [[a3c63e4](https://github.com/stumpapp/stump/commit/a3c63e4597719cafa2a82426e82fe393a73c779d)]
- ⬆️ Bump actions/github-script ([#1206](https://github.com/stumpapp/stump/issues/1206)) [[e4ea29d](https://github.com/stumpapp/stump/commit/e4ea29da319c304446c3ffe2ba33f0ea5e5b41fa)]
- 💄 (expo): Dynamic background gradients for lists ([#1208](https://github.com/stumpapp/stump/issues/1208)) [[f43b471](https://github.com/stumpapp/stump/commit/f43b471413de9cd1b272b6746f8ca1e35df7a2ee)]
- 🔧 Upgrade pdfium-render to 0.9.1 and update docker build process to use ARG TARGETARCH ([#1190](https://github.com/stumpapp/stump/issues/1190)) [[e97500e](https://github.com/stumpapp/stump/commit/e97500e3c8f6f6529547f149e61bdcac051e94bc)]
- ♻️ Refactor reading sessions into unified table ([#1163](https://github.com/stumpapp/stump/issues/1163)) [[65897ec](https://github.com/stumpapp/stump/commit/65897ec36416af04aa53ac7f1bb088af854222d6)]
- ⚡ Implement virtual scrolling for file list in UploadModal ([#1183](https://github.com/stumpapp/stump/issues/1183)) [[a855598](https://github.com/stumpapp/stump/commit/a8555989fd9f0e22490dc0181efee0edc37923b3)]
- ⚡ Serve precompressed frontend assets with brotli and gzip ([#1174](https://github.com/stumpapp/stump/issues/1174)) [[98905f4](https://github.com/stumpapp/stump/commit/98905f4446a5bcf0bbf6607b299537f51c4f0e3d)]
- ⚡ Optimize service worker registration ([#1185](https://github.com/stumpapp/stump/issues/1185)) [[cab27f2](https://github.com/stumpapp/stump/commit/cab27f2479301a7eb4effca5033d57a440c60bbb)]
- 🔧 Pin actions in workflows and swap to &#x60;dtolnay/rust-toolchain&#x60; ([#1178](https://github.com/stumpapp/stump/issues/1178)) [[22cbce6](https://github.com/stumpapp/stump/commit/22cbce6ac79a436fe49a613097e5eb1c151ba712)]
- 🔧 Optimize Cargo profiles for improved performance, bundle size and dev experience ([#1182](https://github.com/stumpapp/stump/issues/1182)) [[c1daf07](https://github.com/stumpapp/stump/commit/c1daf07bec4922a35b62ead725d591e8bce40324)]
- 💄 Migrate to canonical shadcn CSS tokens ([#1180](https://github.com/stumpapp/stump/issues/1180)) [[45bb23b](https://github.com/stumpapp/stump/commit/45bb23b5d2d95fb7e6b2a236cb0f9204c981e5b1)]

### Fixed

- 🐛 (expo): Fix library selection menu placement on Android [[8448f69](https://github.com/stumpapp/stump/commit/8448f69e890e37f1a763194a5b4b732409f3e22c)]
- 🐛 Fix missing &#x60;id&#x60; handling for media filter [[d492a42](https://github.com/stumpapp/stump/commit/d492a42f276928f9e6f13b81fbab4c8332adb5c0)]
- 🐛 (expo): OPDS v1.2 fixes ([#1238](https://github.com/stumpapp/stump/issues/1238)) [[4dc9fd9](https://github.com/stumpapp/stump/commit/4dc9fd99ef20ef7fb53da67c1abc5d421c494d17)]
- 🐛 (expo): Fix missing size from downloads ([#1237](https://github.com/stumpapp/stump/issues/1237)) [[166676e](https://github.com/stumpapp/stump/commit/166676efd870d2bcab83cfcaf12c72abf4054d72)]
- 🐛 Fix &#x60;host&#x60; resolve logic for Kobo sync ([#1230](https://github.com/stumpapp/stump/issues/1230)) [[f22db74](https://github.com/stumpapp/stump/commit/f22db74bda03a230588d449247ded9fa38e88b4a)]
- 🐛 Fix finished session dedupe logic ([#1216](https://github.com/stumpapp/stump/issues/1216)) [[8133db8](https://github.com/stumpapp/stump/commit/8133db8420b8503aec0479d76547dade5c4be46e)]
- 🐛 (expo): Fix offline-to-online sync issues ([#1212](https://github.com/stumpapp/stump/issues/1212)) [[923e4c4](https://github.com/stumpapp/stump/commit/923e4c4e08cd850427e5f3ad70f433d856f10b38)]
- 🐛 Fix browser assumption in LocaleProvider [[e7add05](https://github.com/stumpapp/stump/commit/e7add05014e8ed52f847b9703d96933662cbdbdf)]

### Miscellaneous

- 🌐 Update translations ([#1215](https://github.com/stumpapp/stump/issues/1215)) [[0f2c556](https://github.com/stumpapp/stump/commit/0f2c556d5f9e39b00a60b64a7a9de72022dc76e5)]
-  feat(oidc): add ca_cert_file config option for custom CA certificates ([#1231](https://github.com/stumpapp/stump/issues/1231)) [[309652b](https://github.com/stumpapp/stump/commit/309652bca1b3868768fd31cb7c82b7acd43ba72a)]
- 🌐 (expo): Add batch of localization to app ([#1232](https://github.com/stumpapp/stump/issues/1232)) [[c4d2b85](https://github.com/stumpapp/stump/commit/c4d2b85e254fc9486d8fe06a0d904accfeb88506)]
-  Merge remote-tracking branch &#x27;origin/main&#x27; into nightly [[c2dbb04](https://github.com/stumpapp/stump/commit/c2dbb04a2f1b4462352e4d03102e94dcb0dfcd3c)]
- 🐳 Add manual dispatch for unstable builds [[dd38cc1](https://github.com/stumpapp/stump/commit/dd38cc1fea8db0c5af40665bf3eeb303383c28c5)]
- 💂‍♂️ Update PR template [[c7568e4](https://github.com/stumpapp/stump/commit/c7568e40abea20cd0347df56ef98b1021b70fd16)]
- 💂‍♂️ Add PR template ([#1223](https://github.com/stumpapp/stump/issues/1223)) [[004f728](https://github.com/stumpapp/stump/commit/004f7284c9a39c0dcad388142764358f2839bb73)]
- 📝 Clarify mobile app server compatibility [[d5ffc54](https://github.com/stumpapp/stump/commit/d5ffc549deaa0fd44caa3c75d5feb876cd6972c7)]
- 💂‍♂️ Add PR template ([#1223](https://github.com/stumpapp/stump/issues/1223)) [[1ed0f99](https://github.com/stumpapp/stump/commit/1ed0f99a1e6120f540880cbea009fd47500cd9c9)]
- 🐳 Add &#x60;EXPOSE&#x60; statement to Dockerfile ([#1222](https://github.com/stumpapp/stump/issues/1222)) [[a23adb9](https://github.com/stumpapp/stump/commit/a23adb969c754e910d188eb99988d1a24fd66b9c)]
- 🛂 add PKCE support and remove duplicate openid scope ([#1219](https://github.com/stumpapp/stump/issues/1219)) [[89b017e](https://github.com/stumpapp/stump/commit/89b017ed5bf0f8551814d80898b00cd978c1d3d2)]
- 🌐 Update translations ([#1195](https://github.com/stumpapp/stump/issues/1195)) [[53ffeb0](https://github.com/stumpapp/stump/commit/53ffeb0bed8d5e7261f1235761be0924a2c77a48)]
- 🩹 Add missing selection for library updates ([#1213](https://github.com/stumpapp/stump/issues/1213)) [[d92eedb](https://github.com/stumpapp/stump/commit/d92eedb51eb7265266366df49d439315bdbdbe4b)]
- 🌐 Update translations ([#1194](https://github.com/stumpapp/stump/issues/1194)) [[6e5cebc](https://github.com/stumpapp/stump/commit/6e5cebc525c239c295b3c68e768732ea42a8c9df)]
-  Merge remote-tracking branch &#x27;origin/main&#x27; into nightly [[334d4ed](https://github.com/stumpapp/stump/commit/334d4ed9b8dbc448dfc8f483e8a6518b63eb73f9)]
- 🩹 Add manual denylist for workbox ([#1192](https://github.com/stumpapp/stump/issues/1192)) [[51b2f6d](https://github.com/stumpapp/stump/commit/51b2f6d264ac97ddf4c833a59a47559cfd033a20)]
- 🩹 (expo): Fix sheet not found error ([#1187](https://github.com/stumpapp/stump/issues/1187)) [[8aeb503](https://github.com/stumpapp/stump/commit/8aeb503614d8602ad1ae975d8bd0d6a15d6e05bc)]
-  👷 Add cooldown period and min release age for dependencies updates ([#1177](https://github.com/stumpapp/stump/issues/1177)) [[7d6c65b](https://github.com/stumpapp/stump/commit/7d6c65bfbd9c824fc2eb5b462a285116eadb3a55)]


<a name="0.1.4"></a>
## 0.1.4 (2026-05-28)

### Added

- ✨ (expo): Support volume-based reader navigation ([#1161](https://github.com/stumpapp/stump/issues/1161)) [[5e5a2e0](https://github.com/stumpapp/stump/commit/5e5a2e0dafe09be901c535984616ac1de1a4d65c)]
- ✨ Support tag-based filtering on backend ([#1160](https://github.com/stumpapp/stump/issues/1160)) [[6b3fefd](https://github.com/stumpapp/stump/commit/6b3fefda5c1c6c4c19451ca8a37c5ea65ab5ee15)]

### Changed

- ⬆️ Fix vulnerabilities (&#x60;ws&#x60;, &#x60;qs&#x60;, &#x60;uuid&#x60;, &#x60;js-cookie&#x60;) ([#1179](https://github.com/stumpapp/stump/issues/1179)) [[9a93695](https://github.com/stumpapp/stump/commit/9a93695610c3f073d7f7804493086c857f310846)]
- ♻️ Add infinite scrolling for files in UploadModal ([#1172](https://github.com/stumpapp/stump/issues/1172)) [[f540698](https://github.com/stumpapp/stump/commit/f5406986d9ba413b3bcf62bc6fe45ba78049f0b6)]
- 🍱 Update docs hero images [[f4c8854](https://github.com/stumpapp/stump/commit/f4c88542904ce1b9519425de559ab2f6c9d5cb6e)]

### Fixed

- 🐛 Fix &#x60;AccessAPIKeys&#x60; permission mismatch ([#1171](https://github.com/stumpapp/stump/issues/1171)) [[666bd01](https://github.com/stumpapp/stump/commit/666bd01dc8ab8aa14a8fa9e2e6002d75a2db4196)]
- 🐛 (expo): Fix Android themed icon ([#1162](https://github.com/stumpapp/stump/issues/1162)) [[359ebf0](https://github.com/stumpapp/stump/commit/359ebf00e0e40f91dfe6091d54360c7701bc8d86)]
- 💚 Fix CVE check workflow [[609788d](https://github.com/stumpapp/stump/commit/609788dc74668e39218841b632d14211fd054f88)]

### Miscellaneous

- 🌐 Update translations ([#1164](https://github.com/stumpapp/stump/issues/1164)) [[1aba2c9](https://github.com/stumpapp/stump/commit/1aba2c94b49a91245ab4c8073a9e1d749367a21b)]
- 📝 Add &#x60;Security.md&#x60; [[3feba0a](https://github.com/stumpapp/stump/commit/3feba0abe6bf53d2c2385d15bbb6c299901c3d7d)]
- 📝 Update documentation, readmes, and contributing guidelines [[984c953](https://github.com/stumpapp/stump/commit/984c95321a960b612c9b30bd15697e64e1acded0)]
- 🌐 Update translations ([#1148](https://github.com/stumpapp/stump/issues/1148)) [[4d6cc34](https://github.com/stumpapp/stump/commit/4d6cc347df7a493c1b04bd479486bfaedff58f6b)]
- 📝 Add docs for AUR package [[44c9791](https://github.com/stumpapp/stump/commit/44c979134e1f178e23fb56a05b812fdb1bc5def6)]
- 📝 Fix overflow issues on documentation hero [[ffd2ec0](https://github.com/stumpapp/stump/commit/ffd2ec0278f15f45b82e2be23d6d61297708bcff)]
- 🩹 Fix leftover link in SteppedFormSceneHeader [[7eaa73a](https://github.com/stumpapp/stump/commit/7eaa73a5183083906bb79532b9f4ef61f97fc281)]


<a name="0.1.3"></a>
## 0.1.3 (2026-05-16)

### Added

- 👷‍♂️ Add CVE weekly check [[15c566d](https://github.com/stumpapp/stump/commit/15c566da1bcc9b893eaefbceda2f3d8dc4e4ed1e)]
- ✨ Persist JWT secrets to database ([#1142](https://github.com/stumpapp/stump/issues/1142)) [[73a3f97](https://github.com/stumpapp/stump/commit/73a3f97dd8c1fb6a8190a42cf974693655fc99a1)]
- ✨ (expo): Support 0.5 step for font size [[6a04708](https://github.com/stumpapp/stump/commit/6a04708ea761048bcca408f6800941e8b1dabe7a)]
- ✨ Add validation for metadata provider token ([#1114](https://github.com/stumpapp/stump/issues/1114)) [[fcb0799](https://github.com/stumpapp/stump/commit/fcb079928ca68b796d3dc165c7fc9ca339da41ee)]
- ✨ /♻️ (expo): Improved stats, grid vs list display, and various refactors ([#1113](https://github.com/stumpapp/stump/issues/1113)) [[63e9676](https://github.com/stumpapp/stump/commit/63e967638a18162eee56ed05ef70b0a4a184cf24)]
- ✅ Fix failing OPDS test [[41689ca](https://github.com/stumpapp/stump/commit/41689ca95f49d1bd3887a2babc9f1686d7b462a5)]
- ✨ Intake tags from ComicInfo.xml during scans ([#1110](https://github.com/stumpapp/stump/issues/1110)) [[6a25b07](https://github.com/stumpapp/stump/commit/6a25b07c5444cda782089881f9d60f88353fb549)]
- ✨ Add tag assignment to series and inline tag creation ([#1097](https://github.com/stumpapp/stump/issues/1097)) [[da4c5aa](https://github.com/stumpapp/stump/commit/da4c5aace736104575762cb9680398bc5d578284)]
- ✨ Basic Kobo sync implementation ([#1046](https://github.com/stumpapp/stump/issues/1046)) [[162f749](https://github.com/stumpapp/stump/commit/162f7494750f2fb9b64165fffbaf184b04538490)]
- ✨ Add type-to-confirm dialog for library deletion ([#1078](https://github.com/stumpapp/stump/issues/1078)) [[02eb7c9](https://github.com/stumpapp/stump/commit/02eb7c941e504d2b129e5ebfa708d874e80b2ba0)]
- ✨ Add tag assignment to books management ([#1077](https://github.com/stumpapp/stump/issues/1077)) [[077c0e2](https://github.com/stumpapp/stump/commit/077c0e2970d50ebb35e6b60496772956079beb84)]

### Changed

- ⬆️ Fix vulnerabilities ([#1157](https://github.com/stumpapp/stump/issues/1157)) [[ad5c225](https://github.com/stumpapp/stump/commit/ad5c22591e19b9dce55a1a468e875c8dea289b1a)]
- ♻️ Use consistent read time language ([#1154](https://github.com/stumpapp/stump/issues/1154)) [[e3fb530](https://github.com/stumpapp/stump/commit/e3fb5302fa0e42580a69b23a64a4b3cf476e954b)]
- ♻️ Exclude active series from on deck ([#1146](https://github.com/stumpapp/stump/issues/1146)) [[ed4c1f9](https://github.com/stumpapp/stump/commit/ed4c1f91a90e52bc8069e7530181e404211674bd)]
- 🍱 (expo): Increase canvas for Android app icons ([#1145](https://github.com/stumpapp/stump/issues/1145)) [[4dc5cfe](https://github.com/stumpapp/stump/commit/4dc5cfeb87e29a5edce3eba9a8e6092baee64a9d)]
- ⬆️ Bump drizzle-orm from 0.44.7 to 0.45.2 ([#1130](https://github.com/stumpapp/stump/issues/1130)) [[0da0e57](https://github.com/stumpapp/stump/commit/0da0e57846f82ba016d9add6dba6990e2273780f)]
- ⬆️ Bump @0no-co/graphqlsp from 1.15.1 to 1.15.4 ([#1124](https://github.com/stumpapp/stump/issues/1124)) [[f41d5c7](https://github.com/stumpapp/stump/commit/f41d5c735818777605ac886c4d71555c391950c2)]
- ⬆️ Bump react-native-svg from 15.15.3 to 15.15.4 ([#1125](https://github.com/stumpapp/stump/issues/1125)) [[8672f47](https://github.com/stumpapp/stump/commit/8672f471fb56ab0d86002e714b1c62e4459ddb1f)]
- ♻️ (expo): Refactor completion calculations for ebooks [[436d88e](https://github.com/stumpapp/stump/commit/436d88e57824a1947c56cfe6cff55da6a7f9e1bf)]
- 💄 (expo): Update dropdown styles for Android [[7822295](https://github.com/stumpapp/stump/commit/7822295d93a83840aff59134aae4dbd37a2a9275)]
- ⬆️ Bump ts-essentials from 10.1.1 to 10.2.0 ([#1129](https://github.com/stumpapp/stump/issues/1129)) [[7a1304e](https://github.com/stumpapp/stump/commit/7a1304e24a8b19430f83319adf9d4eefc5940137)]
- ⬆️ Bump react-hook-form from 7.68.0 to 7.74.0 ([#1131](https://github.com/stumpapp/stump/issues/1131)) [[6ed4a8e](https://github.com/stumpapp/stump/commit/6ed4a8ec103205391bda976c49fdbd93b75b6dab)]
- 📌 (expo): Pin &#x60;@shopify/flash-list&#x60; to &#x60;2.1.0&#x60; ([#1133](https://github.com/stumpapp/stump/issues/1133)) [[68e6e9c](https://github.com/stumpapp/stump/commit/68e6e9ceece7ca19579ddcb2e891014341e46d1f)]
- 💄 (expo): Add blur to progress bars and smart list stats ([#1120](https://github.com/stumpapp/stump/issues/1120)) [[50ef3c3](https://github.com/stumpapp/stump/commit/50ef3c398d817654dd04e8a8e8cc3eaaf181556b)]
- 🚨 Fix i18n type issues [[f69b999](https://github.com/stumpapp/stump/commit/f69b999987ed9712be9d40a87f7815dbabdb7d3a)]
- ♻️ Prefer semantic content types when possible ([#1088](https://github.com/stumpapp/stump/issues/1088)) [[ee18114](https://github.com/stumpapp/stump/commit/ee18114f31a80033adadc4d26058e520e524e629)]
- 🔧 Add optional env var to configure directory for Stump.log ([#1082](https://github.com/stumpapp/stump/issues/1082)) [[042111a](https://github.com/stumpapp/stump/commit/042111ae03c6957480bca1f2bb5742ee7442e444)]
- ⬆️ (expo): Upgrade to expo SDK 55 ([#1076](https://github.com/stumpapp/stump/issues/1076)) [[6d78e9c](https://github.com/stumpapp/stump/commit/6d78e9cc495514533198956cf8c2a2780e3cac86)]
- 🔧 (expo): Change configured orientation ([#1060](https://github.com/stumpapp/stump/issues/1060)) [[a4bc3b5](https://github.com/stumpapp/stump/commit/a4bc3b50c6f90b5e840dd209e294ea278b33f7a6)]
- ♻️ Refactor IP extraction to account for proxies better ([#1053](https://github.com/stumpapp/stump/issues/1053)) [[099f733](https://github.com/stumpapp/stump/commit/099f7332410591fb39084fd8014c46a8c8ca0b5f)]
- 🗃️ Add indexes for media and series &#x60;name&#x60; columns ([#1049](https://github.com/stumpapp/stump/issues/1049)) [[2c8e73a](https://github.com/stumpapp/stump/commit/2c8e73a3343131566c5cb668a39d8f24f7822881)]

### Fixed

- 🐛 Fix reading time updates for paged image reader ([#1152](https://github.com/stumpapp/stump/issues/1152)) [[9b1dd14](https://github.com/stumpapp/stump/commit/9b1dd14e9d4e297c6ea33241e6c3c1efd27fcb45)]
- 🐛 (expo): Fix tap zones when zoomed into image [[df7c984](https://github.com/stumpapp/stump/commit/df7c9841b0474b2a0c7e3dd42ce9ca9ee54cbd25)]
- 🐛 (expo): Fix header button colour for pre-ios 26 devices ([#1141](https://github.com/stumpapp/stump/issues/1141)) [[0b9378e](https://github.com/stumpapp/stump/commit/0b9378e0b03b1e32240ad11c864fdf03071a8dbf)]
- 🐛 (expo): Fix undefined image size ([#1138](https://github.com/stumpapp/stump/issues/1138)) [[9f9d351](https://github.com/stumpapp/stump/commit/9f9d35190e83f3e870bf2d0fc3b0fd9bac01b0b7)]
- 🐛 Fix inverted query condition for series completion ([#1134](https://github.com/stumpapp/stump/issues/1134)) [[09b0631](https://github.com/stumpapp/stump/commit/09b0631aefaaf2013a7d8093b89adb7c692cc6aa)]
- 🐛 (expo): Fix image ratio in reader ([#1117](https://github.com/stumpapp/stump/issues/1117)) [[19aa858](https://github.com/stumpapp/stump/commit/19aa858ec2cca44abbd89b2daa905b46ed1bd4ae)]
- 🐛 Fix overeagar decoding for URLs [[9daf324](https://github.com/stumpapp/stump/commit/9daf3241197578f9894dba9d76b0d62a2ebdf8ae)]
- 🐛 Sort latest/continue-reading catalog feeds desc [[cdbeabb](https://github.com/stumpapp/stump/commit/cdbeabbe5df3f234565290e18a38a37c5edbcc7d)]
- 🐛 Use metadata number as series position for OPDS v2 [[fd87fd1](https://github.com/stumpapp/stump/commit/fd87fd15d18aca276c4989332f085740b6f5a19f)]
- 🐛 Mark EPUB as 100% complete when reaching the final page ([#1105](https://github.com/stumpapp/stump/issues/1105)) [[7b13a89](https://github.com/stumpapp/stump/commit/7b13a89544b08347ea35b39affd8afec9f73d19f)]
- 🐛 Sort dynamically added tags alphabetically in TagSelect ([#1096](https://github.com/stumpapp/stump/issues/1096)) [[5195c17](https://github.com/stumpapp/stump/commit/5195c170a1d3c9a2298175fc77ab54adc0db36df)]
- 🐛 (expo): Fix various image reader bugs ([#1091](https://github.com/stumpapp/stump/issues/1091)) [[22e147c](https://github.com/stumpapp/stump/commit/22e147cbf45eb9c6bda28fc1ab821db642597da9)]
- 🐛 Fix HTML parsing for some ebook metadata fields ([#1080](https://github.com/stumpapp/stump/issues/1080)) [[6b0d220](https://github.com/stumpapp/stump/commit/6b0d2204145a623fed710137ebfa3d58893fa468)]
- 🐛 Fix Swfit concurrency crash after expo SDK 55 upgrade ([#1079](https://github.com/stumpapp/stump/issues/1079)) [[1a6932a](https://github.com/stumpapp/stump/commit/1a6932ad8990488597185139a972b4c3f4512ef0)]
- 🐛 (expo): Fix OPDS auth dialog positioning ([#1056](https://github.com/stumpapp/stump/issues/1056)) [[42fde39](https://github.com/stumpapp/stump/commit/42fde391d0cbaf6a5f8d1bdb732c05b33d35e12a)]
- 🐛 Detect missing media when series directory is empty ([#1054](https://github.com/stumpapp/stump/issues/1054)) [[068b6b2](https://github.com/stumpapp/stump/commit/068b6b263f10c75debda45c7bd0e5645900a98f1)]
- 🐛 Adhere to SQLite bind limits for thumbnail-related inserts ([#962](https://github.com/stumpapp/stump/issues/962)) [[bd5959e](https://github.com/stumpapp/stump/commit/bd5959e0d4691744a817a2d4bb4850ec236149c3)]

### Miscellaneous

- 📝 Migrate docs to fumadocs ([#1155](https://github.com/stumpapp/stump/issues/1155)) [[6bd6f24](https://github.com/stumpapp/stump/commit/6bd6f24ce0266da95d52c365f18bf2e63a4f5e15)]
- 🩹 Restore position prefix ([#1149](https://github.com/stumpapp/stump/issues/1149)) [[3a5e065](https://github.com/stumpapp/stump/commit/3a5e0651e86e9ecf5226bafcb05db83873b03e15)]
- 🩹 (expo,android): Fix goToLocation module definition [[ca5533f](https://github.com/stumpapp/stump/commit/ca5533f707142d0d96c210cfa04070cb339becea)]
- 🩹 (expo,android): Fix layout shift when annotation popover is focused [[a015c3d](https://github.com/stumpapp/stump/commit/a015c3dbec935b079e2038aa46abe19a9f12aaf7)]
- 🩹 (expo): Ignore pointer events in reader header when controls closed [[668c2be](https://github.com/stumpapp/stump/commit/668c2bec55ed7d2c0a09aa48e745ac70ae853c4b)]
- 🩹 (expo): Improve misleading position indicators [[51b2429](https://github.com/stumpapp/stump/commit/51b24291211c8702ef4b300bc7047559f40be255)]
- 🔀 Merge remote-tracking branch &#x27;origin/main&#x27; into nightly [[717dee1](https://github.com/stumpapp/stump/commit/717dee1656c07bd139fd8368d142205c83250179)]
- 🩹 Fetch user info from OIDC provider ([#1137](https://github.com/stumpapp/stump/issues/1137)) [[b984b81](https://github.com/stumpapp/stump/commit/b984b81c38361eb22556e7623e456aa062fd39eb)]
- 🌐 Update translations ([#1121](https://github.com/stumpapp/stump/issues/1121)) [[64bd326](https://github.com/stumpapp/stump/commit/64bd3268dd9a1aa6b49f836b9ec43104f410630c)]
- 🌐 Update translations ([#1119](https://github.com/stumpapp/stump/issues/1119)) [[6c3ab6f](https://github.com/stumpapp/stump/commit/6c3ab6f55f1a122bb06cbd8e79813274a2754741)]
- 🌐 Update translations ([#1116](https://github.com/stumpapp/stump/issues/1116)) [[963ea46](https://github.com/stumpapp/stump/commit/963ea46bee69d28a27713ca36e18578157b07d05)]
- 🩹 (expo): Handle 0 pages left without triggering debug analytics [[ef6d7a4](https://github.com/stumpapp/stump/commit/ef6d7a4ac0c60eb035bef28181b12b71dba24b5c)]
-  👷 Add OCI image labels for changelog/metadata discovery ([#1115](https://github.com/stumpapp/stump/issues/1115)) [[85bfad3](https://github.com/stumpapp/stump/commit/85bfad3f9068cc8735922def0195e6ff339d1501)]
-  👷 Remove &#x60;experimental&#x60; from release pipelines ([#1099](https://github.com/stumpapp/stump/issues/1099)) [[6e744e5](https://github.com/stumpapp/stump/commit/6e744e59cb403650c33e09c993ddc6244ffa6c4f)]
- 🌐 Update translations ([#1106](https://github.com/stumpapp/stump/issues/1106)) [[37b104a](https://github.com/stumpapp/stump/commit/37b104a59ad63fb1e142a37e94480aab1a85ba90)]
- 🩹 Parse date parts into single &#x60;published&#x60; for OPDS v2 [[6850292](https://github.com/stumpapp/stump/commit/685029210b4412e2e9e6d7ae09d2914064e6ecb6)]
- 🌐 Localize remaining keys for app appearance settings ([#1109](https://github.com/stumpapp/stump/issues/1109)) [[60c8205](https://github.com/stumpapp/stump/commit/60c8205a99fec3fde7e4567c06d740a27e959c91)]
- 🩹 Fix remaining locale issues via script [[c063678](https://github.com/stumpapp/stump/commit/c06367876e8193366adbb30dac67969060a715fb)]
- 🩹 Add ordering to &#x60;finished_reading_session&#x60; loader [[ac70db8](https://github.com/stumpapp/stump/commit/ac70db873715dfd676422a75ab995931a82c2039)]
- 📝 Update OIDC callback URL in docs&quot; [[7fbfeea](https://github.com/stumpapp/stump/commit/7fbfeea9f86d7702a509ff93f9439286588b97a2)]
- 🩹 More lingering merge issue fixes for locale files [[325c57c](https://github.com/stumpapp/stump/commit/325c57ca5f067fa622b6e545cbb2e28cd823ce08)]
- 🩹 Fix lingering merge issue in locale files [[98e8a07](https://github.com/stumpapp/stump/commit/98e8a071cd6f4f03caccc805eaa6accd19f38660)]
- 🩹 Apply background color for epubjs reader [[748e75f](https://github.com/stumpapp/stump/commit/748e75f8eee7c713f391aa8e35dbc7f254693300)]
-  Merge remote-tracking branch &#x27;origin/main&#x27; into nightly [[6798143](https://github.com/stumpapp/stump/commit/6798143c62f3db5f2382139a14a29f0d94b857fa)]
- 🔀 Merge &#x60;experimental&#x60; into &#x60;nightly&#x60; [[d5f7b5b](https://github.com/stumpapp/stump/commit/d5f7b5b435f1002d9ca84d0cc8a88543cb970f99)]
-  Merge remote-tracking branch &#x27;origin/nightly&#x27; into experimental [[0b93fae](https://github.com/stumpapp/stump/commit/0b93faec661ee78296400c717ef3835bebcaba18)]
- 🔨 Expand t on mobile for interpolation ([#1094](https://github.com/stumpapp/stump/issues/1094)) [[3688e2c](https://github.com/stumpapp/stump/commit/3688e2c2904b5d622c13a3eed0e8ae2296fa6bf3)]
- 📝 Clarify instability of metadata fetching feature [[fdf1a05](https://github.com/stumpapp/stump/commit/fdf1a05c033cce8102d990cfa9746f34eb336c80)]
- 🚧 Metadata fetching foundations and reworked job system ([#1093](https://github.com/stumpapp/stump/issues/1093)) [[df9ec94](https://github.com/stumpapp/stump/commit/df9ec94d1f0f61d22875137d7c9777c577711367)]
- 🌐 Update translations ([#1081](https://github.com/stumpapp/stump/issues/1081)) [[84b609e](https://github.com/stumpapp/stump/commit/84b609e2c26b8f5913ee93024e8b3bcddd5f7d69)]
-  Merge remote-tracking branch &#x27;origin/nightly&#x27; into experimental [[afae567](https://github.com/stumpapp/stump/commit/afae56762d46dbead46d30572ce67c47403dafd0)]
- 🔨 Clean up Android development environment ([#1090](https://github.com/stumpapp/stump/issues/1090)) [[053a64b](https://github.com/stumpapp/stump/commit/053a64b7b9f37cc441a887de5586aafb06014a4a)]
- 🩹 (expo): Fix iOS large title not collapsing on scroll ([#1085](https://github.com/stumpapp/stump/issues/1085)) [[9f6a7c0](https://github.com/stumpapp/stump/commit/9f6a7c036574c377525655a8074f86f7187b2ae3)]
- 🔨 Expand t() to take an optional record for interpolation ([#1084](https://github.com/stumpapp/stump/issues/1084)) [[dccd9df](https://github.com/stumpapp/stump/commit/dccd9dff006f8fecfaced5fca7760abff90ba786)]
- 🌐 Update translations ([#1068](https://github.com/stumpapp/stump/issues/1068)) [[e6bcfe7](https://github.com/stumpapp/stump/commit/e6bcfe7c473f50876ac9af1058331487e0505619)]
-  Merge remote-tracking branch &#x27;origin/nightly&#x27; into experimental [[9140b9b](https://github.com/stumpapp/stump/commit/9140b9be562e6e7d84cc5a4915d8b7b8f06e2d17)]
- 🌐 (expo): Epub locale strings and locale debug option ([#1063](https://github.com/stumpapp/stump/issues/1063)) [[b1ad3ea](https://github.com/stumpapp/stump/commit/b1ad3ea3a687912cfe82bce3997fa8a4453fb857)]
-  Merge remote-tracking branch &#x27;origin/nightly&#x27; into experimental [[cb7aa57](https://github.com/stumpapp/stump/commit/cb7aa57c3902ff0ca9b673b58119069354a8ed2b)]
-  Merge remote-tracking branch &#x27;origin/nightly&#x27; into experimental [[4eb913f](https://github.com/stumpapp/stump/commit/4eb913fe64ecd03a8e51e64b334504c322b4b702)]
- 🩹 (expo): Add explicit &#x60;i18next&#x60; and &#x60;react-i18next&#x60; dependencies for &#x60;@stump/i18n&#x60; package [[cecb71f](https://github.com/stumpapp/stump/commit/cecb71f21cade7f26e743f1e4c36ad0972e9954f)]
- 📝 Clarify OIDC config for TOML ([#1057](https://github.com/stumpapp/stump/issues/1057)) [[ecb2762](https://github.com/stumpapp/stump/commit/ecb276237b095dcd595b5a8a2ea1e9c7ac5b9714)]
-  Merge remote-tracking branch &#x27;origin/nightly&#x27; into experimental [[48414e4](https://github.com/stumpapp/stump/commit/48414e498da2839089b35d57f6373bd10439dae2)]
- 🛂 Restrict default user permissions ([#1032](https://github.com/stumpapp/stump/issues/1032)) [[f836423](https://github.com/stumpapp/stump/commit/f83642334eb05a18bf6b5945cda4af0f6adcd2c4)]


<a name="0.1.2"></a>
## 0.1.2 (2026-04-16)

### Added

- ✨ Tags management page ([#1040](https://github.com/stumpapp/stump/issues/1040)) [[a500ffd](https://github.com/stumpapp/stump/commit/a500ffdacfe870de128e86be26889aa34c3d1b61)]
- ✨ Darkreader support and new &#x60;Midnight&#x60; theme ([#1038](https://github.com/stumpapp/stump/issues/1038)) [[e28f568](https://github.com/stumpapp/stump/commit/e28f5687ed7d8dd52fde796f74a22726399165de)]

### Changed

- 🚨 Fix prettier lints [[7995b61](https://github.com/stumpapp/stump/commit/7995b61a0b5c451fb4aa6aee789e6516b04ca0b1)]
- ♻️ Adjust darkreader meta tag behavior ([#1043](https://github.com/stumpapp/stump/issues/1043)) [[0b7118b](https://github.com/stumpapp/stump/commit/0b7118bd7f3b0cefb7120eb64f020443d571738a)]
- 🔧 rerun build script when GIT_REV or BUILD_CHANNEL changes ([#1039](https://github.com/stumpapp/stump/issues/1039)) [[361b1c5](https://github.com/stumpapp/stump/commit/361b1c530781c70c11f28a24b53b0ea6af8d31a6)]
- ⬆️ Bump @typescript-eslint/parser from 8.48.1 to 8.58.0 ([#1022](https://github.com/stumpapp/stump/issues/1022)) [[957bba8](https://github.com/stumpapp/stump/commit/957bba88d71d3e762879b1df3a2b248d41e963ee)]
- ⬆️ Bump @graphql-codegen/near-operation-file-preset ([#1023](https://github.com/stumpapp/stump/issues/1023)) [[4291615](https://github.com/stumpapp/stump/commit/42916153a204d8f1a469d23c70cc5645c683c8fd)]
- ⬆️ Bump jest and @types/jest ([#1020](https://github.com/stumpapp/stump/issues/1020)) [[b08557d](https://github.com/stumpapp/stump/commit/b08557d2de03b091f449851df3d477692b0b843f)]
- ⬆️ Bump @react-native-community/slider from 5.0.1 to 5.1.2 ([#1026](https://github.com/stumpapp/stump/issues/1026)) [[6c77226](https://github.com/stumpapp/stump/commit/6c77226373f0f4d24c12635825bc16e022f2464f)]
- ⬆️ Bump @rn-primitives/tabs from 1.2.0 to 1.4.0 ([#1027](https://github.com/stumpapp/stump/issues/1027)) [[c9e5902](https://github.com/stumpapp/stump/commit/c9e590284a414a95dd97a4d761bc22f8c0e17ac2)]
- ⬆️ Bump eslint-plugin-prettier from 5.5.4 to 5.5.5 ([#1024](https://github.com/stumpapp/stump/issues/1024)) [[6ea6769](https://github.com/stumpapp/stump/commit/6ea6769634fc9af53c69d67b5e1f1d93328a098e)]
- ⬆️ Bump zustand from 4.5.7 to 5.0.12 ([#997](https://github.com/stumpapp/stump/issues/997)) [[e150227](https://github.com/stumpapp/stump/commit/e1502278ad58d4f8cb8478c26dc487e5cf78964f)]
- ⬆️ Bump i18next from 23.16.8 to 26.0.1 ([#1004](https://github.com/stumpapp/stump/issues/1004)) [[77c7aa7](https://github.com/stumpapp/stump/commit/77c7aa734f844145345d5391690cfd32c1693608)]
- ⬆️ Upgrade tailwind ([#1016](https://github.com/stumpapp/stump/issues/1016)) [[c618747](https://github.com/stumpapp/stump/commit/c618747baace06b4c0eafb8b9251786ff5c234e5)]

### Removed

- ➖ Replace &#x60;once_cell::Lazy&#x60; with &#x60;std::sync::LazyLock&#x60; ([#1075](https://github.com/stumpapp/stump/issues/1075)) [[851a245](https://github.com/stumpapp/stump/commit/851a2458174a1550745ae74edb2823e3088e5259)]
- 🔥 Remove Prisma-to-SeaORM backfilling [[9ded63d](https://github.com/stumpapp/stump/commit/9ded63df5116b4de876298f716b05a21e5d82012)]

### Fixed

- 🐛 Fix conversion of thumbnail config for &#x60;resizeMethod&#x60; of &#x60;null&#x60; ([#1070](https://github.com/stumpapp/stump/issues/1070)) [[4191b52](https://github.com/stumpapp/stump/commit/4191b52970b34fc08d600505e88e1b4ac9846b40)]
- 🐛 Fix unique constraint violation during OIDC account migration ([#1059](https://github.com/stumpapp/stump/issues/1059)) [[ea7e079](https://github.com/stumpapp/stump/commit/ea7e079faf22f9275bd69b551c4c6f881686f10f)]
- 💚 Update binary CI checkout actions ([#1048](https://github.com/stumpapp/stump/issues/1048)) [[1591f91](https://github.com/stumpapp/stump/commit/1591f91b3cc453087516595127edf67185f3e775)]
- 🐛 Fix manifest cleanup in docker build ([#991](https://github.com/stumpapp/stump/issues/991)) [[49a8d14](https://github.com/stumpapp/stump/commit/49a8d141c7ecda69e95185085accb05b4e6feb5a)]

### Miscellaneous

-  Merge remote-tracking branch &#x27;origin/main&#x27; into release/v0.1.2 [[d5a48ca](https://github.com/stumpapp/stump/commit/d5a48ca48694fcac5614cc704bce7894d68c6b09)]
- 🩹 Ensure OIDC migration remaps preferences ([#1067](https://github.com/stumpapp/stump/issues/1067)) [[1520ee3](https://github.com/stumpapp/stump/commit/1520ee31a4834106ceb3f64f68aed6617f54af62)]
- 🌐 (German): Update translations ([#1061](https://github.com/stumpapp/stump/issues/1061)) [[202e7fc](https://github.com/stumpapp/stump/commit/202e7fcf2990c77422dc0aff37540401e67ec803)]
- 📝 Update documentation, fix landing page style resolution [[b5034ce](https://github.com/stumpapp/stump/commit/b5034ceaaafb26054c8d3965357a13add9b05f51)]
- 📝 Update 0.1.0 documentation language [[601686b](https://github.com/stumpapp/stump/commit/601686b134f325e257e7f7835ed93a657ef978af)]
- 🌐 (German): Update translations ([#1058](https://github.com/stumpapp/stump/issues/1058)) [[8e8925e](https://github.com/stumpapp/stump/commit/8e8925ef449d8fd1d5adb948d862ed05aab2270f)]
- 🌐 (Polish) Update translations ([#1050](https://github.com/stumpapp/stump/issues/1050)) [[48273d9](https://github.com/stumpapp/stump/commit/48273d9cdb57d19dfe900da1112b5e90b325dd12)]
- 🌐 Update translations ([#1045](https://github.com/stumpapp/stump/issues/1045)) [[ba9aa2e](https://github.com/stumpapp/stump/commit/ba9aa2ebaa80cb750736e49a0744f3bce503bae8)]
- 🔀 Merge remote-tracking branch &#x27;origin/experimental&#x27; into nightly [[6a1e36a](https://github.com/stumpapp/stump/commit/6a1e36afee137f04efd630efd6df8f5570af071f)]
- 🌐 Update translations ([#1033](https://github.com/stumpapp/stump/issues/1033)) [[b6cda00](https://github.com/stumpapp/stump/commit/b6cda00b38c53675d9eba438907e288aad85013d)]
- 🌐 (expo): Start localization support ([#1037](https://github.com/stumpapp/stump/issues/1037)) [[cdd0e65](https://github.com/stumpapp/stump/commit/cdd0e65e417fbdc35ec2ea0fd59201c322a9563b)]
- 🔨 Use the same Rust version from the Nix flake ([#1034](https://github.com/stumpapp/stump/issues/1034)) [[421e71f](https://github.com/stumpapp/stump/commit/421e71ffb3c68b899d3c436873652daf46b292ba)]
-  Merge remote-tracking branch &#x27;origin/nightly&#x27; into experimental [[2751763](https://github.com/stumpapp/stump/commit/275176382257c26907ecc7b4ea1c01b08ec60460)]
- 🌐 Update translations ([#1030](https://github.com/stumpapp/stump/issues/1030)) [[58f170e](https://github.com/stumpapp/stump/commit/58f170e312f89ff20b911303edd6050f0b501014)]
- 🌐 Update translations ([#1010](https://github.com/stumpapp/stump/issues/1010)) [[4b7bb22](https://github.com/stumpapp/stump/commit/4b7bb229b7e4f83a6212164505618708151446a3)]
-  Merge remote-tracking branch &#x27;origin/nightly&#x27; into experimental [[a27583a](https://github.com/stumpapp/stump/commit/a27583a536fe866ebd66d0890f30f67c47ad76a4)]


<a name="0.1.1"></a>
## 0.1.1 (2026-04-01)

### Added

- ✨ Display table for missing items in library ([#1013](https://github.com/stumpapp/stump/issues/1013)) [[ff6a060](https://github.com/stumpapp/stump/commit/ff6a060e972b1c8ec1cfa1d9777996e6802073a0)]
- ✨ Add published date and series start year smart list filters [[6d26386](https://github.com/stumpapp/stump/commit/6d26386ec46d2844931a429c56d461591fdb3fb8)]
- 🔊 (expo): Add optional debug analytics preference [[1515c67](https://github.com/stumpapp/stump/commit/1515c67198a182b12f74d3a480f793faf7baa2b9)]
- ✨ Support extra OIDC token audiences ([#979](https://github.com/stumpapp/stump/issues/979)) [[8d1497d](https://github.com/stumpapp/stump/commit/8d1497dc5daed16723701f98b5d72792baefacfe)]
- ✨ (expo): Search history and favorite searches ([#977](https://github.com/stumpapp/stump/issues/977)) [[b7bd36c](https://github.com/stumpapp/stump/commit/b7bd36c7fb2d7d25aa935b2e3668be38c3dd4246)]
- ✨ /💄 Library-bound layout preferences and unify UI&#x27;s ([#960](https://github.com/stumpapp/stump/issues/960)) [[f5cda71](https://github.com/stumpapp/stump/commit/f5cda71b30bb0d3354d89ae42a6e6e5a46612e80)]
- ✨ (expo): Add preference to control &#x60;resizeMode&#x60; on thumbnails ([#927](https://github.com/stumpapp/stump/issues/927)) [[66beee1](https://github.com/stumpapp/stump/commit/66beee1e5f0eca1114bb7cfe04e9fca058abdbf9)]
- ✨ Overhaul book club backend and build out initial mobile app integrations ([#942](https://github.com/stumpapp/stump/issues/942)) [[c5d9de9](https://github.com/stumpapp/stump/commit/c5d9de9eb80e5d7ff8971e1f713f7b8e82e0d678)]
- ✨ Improve OPDS v1.2 book browsing and search ([#718](https://github.com/stumpapp/stump/issues/718)) ([#954](https://github.com/stumpapp/stump/issues/954)) [[993abc8](https://github.com/stumpapp/stump/commit/993abc867c12370c3478a19907d9cce142c591bf)]

### Changed

- ♻️ Switch &#x60;email&#x60; crate to use plain text for attachment emails ([#1012](https://github.com/stumpapp/stump/issues/1012)) [[9e7ee87](https://github.com/stumpapp/stump/commit/9e7ee87b8c7022b94dd0ccee02a1eb3f1f7717ab)]
- ♻️ (expo): Remove gorhom sheet and unused dialog component ([#1014](https://github.com/stumpapp/stump/issues/1014)) [[171cdd6](https://github.com/stumpapp/stump/commit/171cdd6fcf72a033da8f09b982bca9b97c0c80eb)]
- ⬆️ Bump react-native-edge-to-edge from 1.7.0 to 1.8.1 ([#1003](https://github.com/stumpapp/stump/issues/1003)) [[8505d1d](https://github.com/stumpapp/stump/commit/8505d1d507ecea5dea61c2284024572e1aa8250e)]
- 🔧 (expo): Filter false-positive sheet errors and disable sentry in dev [[6e7022f](https://github.com/stumpapp/stump/commit/6e7022f5d9203bc74a461e52ecc508d31b0ee788)]
- ⬆️ Bump rimraf from 5.0.10 to 6.1.3 ([#1000](https://github.com/stumpapp/stump/issues/1000)) [[7db446a](https://github.com/stumpapp/stump/commit/7db446a26228856c47e4e034a6a5b795c061506e)]
- ⬆️ Bump nativewind from 4.2.1 to 4.2.3 ([#1008](https://github.com/stumpapp/stump/issues/1008)) [[713c07b](https://github.com/stumpapp/stump/commit/713c07bd5dadc083f4d77b1ab537150c9a33a473)]
- ⬆️ Bump @rn-primitives/avatar from 1.1.0 to 1.4.0 ([#1007](https://github.com/stumpapp/stump/issues/1007)) [[ef57638](https://github.com/stumpapp/stump/commit/ef57638ffa0e949fd9de5322bd8ec8e25881520b)]
- ⬆️ Bump actions/checkout from 2 to 6 ([#996](https://github.com/stumpapp/stump/issues/996)) [[ecafd44](https://github.com/stumpapp/stump/commit/ecafd44ffc3ecbb056dbf0388eb3bbc83d1cd2d5)]
- ⬆️ Bump lerna from 9.0.3 to 9.0.7 ([#1001](https://github.com/stumpapp/stump/issues/1001)) [[e18337a](https://github.com/stumpapp/stump/commit/e18337aa84225d3fa325761a10eab9d84c11fe27)]
- ⬆️ Bump actions/download-artifact from 4 to 8 ([#995](https://github.com/stumpapp/stump/issues/995)) [[5ebd64e](https://github.com/stumpapp/stump/commit/5ebd64e1c6387c4614cf847ee9fd5dc957fa6618)]
- ⬆️ Bump cachix/install-nix-action from 17 to 31 ([#994](https://github.com/stumpapp/stump/issues/994)) [[9c7baab](https://github.com/stumpapp/stump/commit/9c7baabe2d54fade4e2c677f54f3d69d6ac1d0ac)]
- ⬆️ Bump dorny/paths-filter from 2 to 4 ([#993](https://github.com/stumpapp/stump/issues/993)) [[60c83e7](https://github.com/stumpapp/stump/commit/60c83e77fb12c3024edf5ec3a179abbbcee09f8d)]
- 🔧 Adjust &#x60;target-branch&#x60; for dependabot PRs [[b9f808f](https://github.com/stumpapp/stump/commit/b9f808f583cc49673ffecbfc7ae3b344a051c4c4)]
- 🔧 Add &#x60;dependabot.yml&#x60; config ([#992](https://github.com/stumpapp/stump/issues/992)) [[757f715](https://github.com/stumpapp/stump/commit/757f71556a03bc7ca5ee9724a22c29653f60e149)]
- ♻️ /✨ (expo): Refactor &#x60;epub&#x60; store and support basic jump history ([#983](https://github.com/stumpapp/stump/issues/983)) [[cfedfc0](https://github.com/stumpapp/stump/commit/cfedfc0e50c4f396c4040a2f97810ac3feaaba6d)]
- 💄 (expo): Add various confirmation alerts ([#988](https://github.com/stumpapp/stump/issues/988)) [[2bfd4b1](https://github.com/stumpapp/stump/commit/2bfd4b1feadb5173e972487c542538ffbb55463e)]
- 💄 (expo): Add page numbers to local epubs, refresh download row items and data usage ([#982](https://github.com/stumpapp/stump/issues/982)) [[996197f](https://github.com/stumpapp/stump/commit/996197ffce6cefef9a1903b28c046bf597b11b47)]
- 💄 (expo): Add minimal reader preference ([#981](https://github.com/stumpapp/stump/issues/981)) [[9fdf657](https://github.com/stumpapp/stump/commit/9fdf65715de528f463a1822c960a9a7b14323e2f)]
- 💄 (expo): Add basic progression indicator to book grid items [[fbf79fc](https://github.com/stumpapp/stump/commit/fbf79fc44f8afd464f78f1d0fa0a830a95e927c5)]
- 💄 (expo): Update OPDS v1.2 publication overview [[14ed09d](https://github.com/stumpapp/stump/commit/14ed09d42519fd77361adc69bedfb8b9aea375d4)]
- 💄 (expo): Update OPDS v2 publication overview [[214c709](https://github.com/stumpapp/stump/commit/214c7097fc2c9ac71039af46945cdeeee53e8b2f)]
- 💄 (expo): Slightly tweak settings buttons [[7df2c86](https://github.com/stumpapp/stump/commit/7df2c86c3ad32b6a788ebf1a4ea5a6023965a7d4)]
- 🚨 Fix cargo fmt lint [[3f1355d](https://github.com/stumpapp/stump/commit/3f1355d712d7790561259abd32cb718c9d602192)]
- 🔧 Add &#x60;book_completion_dedup_timeout_secs&#x60; to stump config [[72a617e](https://github.com/stumpapp/stump/commit/72a617e1f8c3fdd19becd473685b09108635868b)]
- 🎨 (expo): Refresh offline book overview using new patterns [[413bec8](https://github.com/stumpapp/stump/commit/413bec8986b1e299f3e2eefc5ed88a396f7ae14e)]
- 🔧 Increase GraphQL &#x60;limit_depth&#x60; to 15 ([#974](https://github.com/stumpapp/stump/issues/974)) [[697d63f](https://github.com/stumpapp/stump/commit/697d63f7786bdf7fbcec3ea458575350099ef5cc)]
- 🔧 Update Nix flake ([#966](https://github.com/stumpapp/stump/issues/966)) [[67446fd](https://github.com/stumpapp/stump/commit/67446fdcedb1d918f9fcad73ef5a23a30218784b)]

### Fixed

- 🐛 Add camelCase serde rename to &#x60;OidcConfigResponse&#x60; [[12323fa](https://github.com/stumpapp/stump/commit/12323fabde4edf92881adac6078da6b4124d8f49)]
- 💚 Allow either runner to pick up release workflow [[564f962](https://github.com/stumpapp/stump/commit/564f962733de849351615926cdbb453416fa2227)]
- 🐛 (expo): Fix OPDS search not rendering root-level publications [[677d871](https://github.com/stumpapp/stump/commit/677d871d41d1838a11e70bbecddc4086e55afe3a)]
- 🐛 Fix &#x60;elapsed_seconds&#x60; data loss when manually marking entire series as read [[48fe930](https://github.com/stumpapp/stump/commit/48fe930df43ec267f0f9b687391b33cfc7592ccf)]
- 🐛 Fix &#x60;elapsed_seconds&#x60; data loss when manually marking book as read [[520228a](https://github.com/stumpapp/stump/commit/520228a864a0952a217738ef6e86f38551d7bed2)]
- 🐛 (expo): Fix progression parsing for offline &#x60;epubProgress&#x60; [[36c4411](https://github.com/stumpapp/stump/commit/36c4411cc62ea43d6b4060f47671b1947d973b69)]
- 🐛 (expo, android) Fix annotation popup position by anchoring to DecorView [[a899ad0](https://github.com/stumpapp/stump/commit/a899ad0e62a76ddb7e607921b77aa925a9b7d318)]
- 🐛 (expo) Always register clubs Tabs.Screen to fix label and icon on Android [[b76b864](https://github.com/stumpapp/stump/commit/b76b86482222f93c0101d32116402ff12cb75c74)]
- 🐛 (expo) Decode HTML entities in series position indicator label [[4b26ac2](https://github.com/stumpapp/stump/commit/4b26ac22e111edbfc8c002ad2d228f9aa045c9ec)]
- 🐛 (expo) sync brightness slider thumb position with system brightness [[7a612da](https://github.com/stumpapp/stump/commit/7a612da7423e17f67730eb29f9c32358a6b2e14a)]
- 🐛 (expo): Fix offline continue reading section from showing finished books [[0aaded0](https://github.com/stumpapp/stump/commit/0aaded082f43b73c6dc3d69559bd1d584e0d214b)]
- 🐛 (expo): Ensure drizzle migration works before init download queue [[6c80b7a](https://github.com/stumpapp/stump/commit/6c80b7a71d664bb06b2ad1ffbc6db13f98285371)]
- 🐛 Keep active-to-finished session dance in single tx [[7f5e6cc](https://github.com/stumpapp/stump/commit/7f5e6cc04060446fbaebb1b0be3f1a3e77389f60)]
- 🐛 Tentative fix for email send issues ([#978](https://github.com/stumpapp/stump/issues/978)) [[92e8618](https://github.com/stumpapp/stump/commit/92e8618900c742be7af4e64ef17b373e384e134a)]
- 🐛 (expo): Strip HTML for markdown content [[8356a0f](https://github.com/stumpapp/stump/commit/8356a0fd5e49be7a2d7edaae8f56605b0235a78b)]
- 🐛 (expo): Fix OPDS v2 pagination issues ([#972](https://github.com/stumpapp/stump/issues/972)) [[5ada5f0](https://github.com/stumpapp/stump/commit/5ada5f0c81cbc66352a7fe80360deb2e798b9df7)]
- 🐛 Fix enqueueing of wrong job after thumb upload [[7550476](https://github.com/stumpapp/stump/commit/75504764b0950dcf65721bc9271dbd21e4cf1076)]
- 🐛 Fix book thumbnail upload by using correct &#x60;useGraphQLUploadMutation&#x60; [[726d441](https://github.com/stumpapp/stump/commit/726d4419ca4d309eb6381766f3f3ef8be52b75fd)]
- 🐛 Fix cors issues when attempting to no-cache re-fetch thumb [[03edba6](https://github.com/stumpapp/stump/commit/03edba69ab3a2a40a6bf4034f77d8b87d1395626)]
- 🐛 Fix logic for hiding book action menu [[2476dd7](https://github.com/stumpapp/stump/commit/2476dd7369a6b4742b69a511a0edff0962224e8a)]
- 🐛 Fix permissions for replacing book thumbnails ([#957](https://github.com/stumpapp/stump/issues/957)) [[4edaa51](https://github.com/stumpapp/stump/commit/4edaa51a31448e824f9cb3453d83164c7ff99e21)]

### Miscellaneous

-  Merge branch &#x27;experimental&#x27; into nightly [[520d9d0](https://github.com/stumpapp/stump/commit/520d9d08d4fe3c141028272f86869604b71c8c10)]
- 🌐 Update translations ([#967](https://github.com/stumpapp/stump/issues/967)) [[e2c8f6a](https://github.com/stumpapp/stump/commit/e2c8f6a5d03c51c3623a9688139b8157c6460c25)]
-  Merge remote-tracking branch &#x27;origin/nightly&#x27; into experimental [[0819d2c](https://github.com/stumpapp/stump/commit/0819d2c67098ecb41ee787bb3b7c07f88724c02b)]
-  Merge remote-tracking branch &#x27;origin/main&#x27; into nightly [[b2475a7](https://github.com/stumpapp/stump/commit/b2475a7bbaf4fcd7b6fb5d347f2f6cc2454ca575)]
- 🔀 Merge &#x60;experimental&#x60; into &#x60;nightly&#x60; [[ecbe800](https://github.com/stumpapp/stump/commit/ecbe8006b1d5a7f945e189dcf51144832b2fadd2)]
- 📝 Update KoReader integration docs [[df11fa7](https://github.com/stumpapp/stump/commit/df11fa73d1b1589e8d8f6d5f38201f03360c6bc4)]
- 🌐 Add missing localization keys for EDIT_THUMBNAILS [[af55999](https://github.com/stumpapp/stump/commit/af5599910bc5eb8d4f1c7b1ad4385b8e7507bf7b)]


<a name="0.1.0"></a>
## 0.1.0

### Added

- ✨ Support basic OPDS v2 filtered feeds [[7a385c8](https://github.com/stumpapp/stump/commit/7a385c8d31a9ee02c0fdfb0692c76e078cbc4673)]
- ✨ (expo): Add &#x60;Up Next&#x60; section for book series [[159d96f](https://github.com/stumpapp/stump/commit/159d96f02f23f2382e78b8e7b4ddc594aa676a10)]
- ✨ (expo): Add support for more OPDS metadata UI elements ([#939](https://github.com/stumpapp/stump/issues/939)) [[c75898f](https://github.com/stumpapp/stump/commit/c75898fcba9a5247581724dd78ca68ffb3f43e05)]
- ✨ (expo): Enhance OPDS metadata display [[6156214](https://github.com/stumpapp/stump/commit/61562141d09be458d8bfbdf3b7a0efbb55f6b109)]
- ✨ (expo): Add grid view for smart list items ([#926](https://github.com/stumpapp/stump/issues/926)) [[da685ff](https://github.com/stumpapp/stump/commit/da685ff89c3b41313eaf70f771feb67d3c72e039)]
- ✨ (expo): Support OPDS v1.2 ([#923](https://github.com/stumpapp/stump/issues/923)) [[dacd72b](https://github.com/stumpapp/stump/commit/dacd72bc80bf8befba1944f16aa7cc056dc48606)]
- ✨ (expo): Support basic smart list features ([#920](https://github.com/stumpapp/stump/issues/920)) [[b2b7b9c](https://github.com/stumpapp/stump/commit/b2b7b9cdfb5dda009dd73e0af86144ad6cf0aa53)]
- ✨ (expo): Support imports and series downloading ([#914](https://github.com/stumpapp/stump/issues/914)) [[ece5ec2](https://github.com/stumpapp/stump/commit/ece5ec22993feb9da7dcc4096cc975b57c96fe06)]
- ✨ (expo): Add overview sheets for libraries and series [[447723e](https://github.com/stumpapp/stump/commit/447723e6cdafef222a4897f36edb149d2916eedf)]
- ✨ (expo): Support &#x60;metadata.subtitle&#x60; for OPDS feeds if provided [[5050cb9](https://github.com/stumpapp/stump/commit/5050cb9fc8905bddd139adb03962cdd08d411a8a)]
- ✨ (expo): Support notes and highlights ([#900](https://github.com/stumpapp/stump/issues/900)) [[3de5725](https://github.com/stumpapp/stump/commit/3de572517e2a47b67b9ca78e0526686ee16c07db)]
- ✨ (expo): Add overview and additional actions for downloaded books [[2b62bd5](https://github.com/stumpapp/stump/commit/2b62bd59ed728e1e8b9fce1b2e41c660864f3661)]
- ✨ (expo): Support bidirectional sync of progress [[857351f](https://github.com/stumpapp/stump/commit/857351fcd41378e1a32d1b96e4af69b0647c8ded)]
- ✨ (expo): Support bookmarking and theme customizations ([#867](https://github.com/stumpapp/stump/issues/867)) [[2c82e95](https://github.com/stumpapp/stump/commit/2c82e9561cf64c6561e539303bb003e870d261ff)]
- ✨ Changes to support Komf integration ([#883](https://github.com/stumpapp/stump/issues/883)) [[4d0113b](https://github.com/stumpapp/stump/commit/4d0113bd5ea1aa3c5a0ce69b47d99e2202cbea9b)]
- ✨ Add OPDS v2 progression update support [[6aaf8f0](https://github.com/stumpapp/stump/commit/6aaf8f0fc44bcf9ff100d36074577a651ee47e25)]
- ✨ (expo): Add downloading for OPDS and ⚡ Improve analysis performance ([#872](https://github.com/stumpapp/stump/issues/872)) [[09be2ae](https://github.com/stumpapp/stump/commit/09be2aec82f64f1b50214f6211a93a6e4c9f0c50)]
- 🔊 (expo): Enhance error reporting to include routing and hang detection [[8e077a7](https://github.com/stumpapp/stump/commit/8e077a77f3a082ee6fcaf762365087c4d965dc7d)]
- ✨ Add library view configuration options ([#859](https://github.com/stumpapp/stump/issues/859)) [[3e1db59](https://github.com/stumpapp/stump/commit/3e1db596285cfa1f8bd879b341e79c24b9069808)]
- ✨ Add on deck section to web app home ([#861](https://github.com/stumpapp/stump/issues/861)) [[3e92d26](https://github.com/stumpapp/stump/commit/3e92d26b4e224b88496e6667ca363188738a26a1)]
- 👷‍♂️ Use &#x60;nightly&#x60; branch for &#x60;nightly.yml&#x60; [[256da8d](https://github.com/stumpapp/stump/commit/256da8d12caa2a0dc8c869f9880d593757267f7c)]
- ✨ (expo): Thumbnail placeholders ([#816](https://github.com/stumpapp/stump/issues/816)) [[75240c5](https://github.com/stumpapp/stump/commit/75240c53a94e55278c8f2f8cdfbb40f7a97cd4e5)]
- ✨ (expo): Highlight current chapter in TOC [[8f9221d](https://github.com/stumpapp/stump/commit/8f9221d1076fd76b3086189038081f97bf175ef4)]
- ✨ Show build channel information in settings ([#817](https://github.com/stumpapp/stump/issues/817)) [[4fd5734](https://github.com/stumpapp/stump/commit/4fd5734daf959198d529421b42865aa672f43429)]
- ✨ (expo): Offline reading support ([#811](https://github.com/stumpapp/stump/issues/811)) [[61da8d6](https://github.com/stumpapp/stump/commit/61da8d6a9e3f4470ddcc1d2cc7f812aea948d946)]
- 👷‍♂️ Adjust unstable workflow [[eb9d822](https://github.com/stumpapp/stump/commit/eb9d8221bf1bc4dd776354d7066a18ba8c69f620)]
- ✅ Fix failing XML parsing test [[f1470b7](https://github.com/stumpapp/stump/commit/f1470b7f340f0f9c6b589888cb04a1a9db23b036)]
- ✨ Basic browser thumbnail ratio selector  ([#808](https://github.com/stumpapp/stump/issues/808)) [[dd72e4a](https://github.com/stumpapp/stump/commit/dd72e4a5d3a472e6148a855961919784d4f60c4e)]
- ✨ Toggle requirement of ctrl / cmd for panzoom ([#807](https://github.com/stumpapp/stump/issues/807)) [[cbf680f](https://github.com/stumpapp/stump/commit/cbf680f5a338b6c73174e1bf53c7020445001fe8)]
- ✨ Support auto-filling credentials [[feaf98c](https://github.com/stumpapp/stump/commit/feaf98cea99f348371d8852f57f759653055ad09)]
- ✨ (expo): Support deletion of downloaded book and bottom sheet for descriptions [[7279262](https://github.com/stumpapp/stump/commit/7279262b5e184050c4ffcf6da6fac8eb85b09c6d)]
- ✨ (expo): Support scan library from app [[5f04d7b](https://github.com/stumpapp/stump/commit/5f04d7bb56e9e7657135a647066da557d8a1ef57)]
- ✨ Support &#x60;format&#x60;, &#x60;series_group&#x60;, &#x60;story_arc&#x60;, and &#x60;story_arc_number&#x60; [[975d3ec](https://github.com/stumpapp/stump/commit/975d3ec00965b801e655cb98f0d191484652c010)]
- ✨ Add &#x60;System&#x60; theme that respects light or dark preference [[f20e1dd](https://github.com/stumpapp/stump/commit/f20e1dd3f36b8a3f20ff1107d793ccf3e015e057)]
- ✨ Support &#x60;ENABLE_OPDS_PROGRESSION&#x60; config variable [[8e3f8d7](https://github.com/stumpapp/stump/commit/8e3f8d7d6875fc2a84d5a5e21424224919110552)]
- ✨ PDF configuration options ([#780](https://github.com/stumpapp/stump/issues/780)) [[e6f7d63](https://github.com/stumpapp/stump/commit/e6f7d63e14ef492021d81550cab606ead1675219)]
- ✨ (expo): Basic Thumbnail Ratio Selector ([#779](https://github.com/stumpapp/stump/issues/779)) [[6206b95](https://github.com/stumpapp/stump/commit/6206b9546ca14bc89e3c6f6f7375c317ffbd32d5)]
- ✨ (expo): POC Readium reader and ♻️ Refactor SeaORM initial migration ([#775](https://github.com/stumpapp/stump/issues/775)) [[46d01bc](https://github.com/stumpapp/stump/commit/46d01bc7236c29a21a79c665d55dba95da29b4f2)]
- ✨ (expo): Basic mobile file browser ([#758](https://github.com/stumpapp/stump/issues/758)) [[f381254](https://github.com/stumpapp/stump/commit/f381254479562fc08533f1a5511494e43cdb774e)]
- ✨ Support basic metadata editing and calibre tags ([#735](https://github.com/stumpapp/stump/issues/735)) [[12a33c5](https://github.com/stumpapp/stump/commit/12a33c5206f57a82953f85a78743e069eed8c223)]
- ✨ Adjustable cover sizes ([#724](https://github.com/stumpapp/stump/issues/724)) [[91dc294](https://github.com/stumpapp/stump/commit/91dc2949546574aa55e27f252440da5f4ac80f27)]
- 👷‍♂️ Unstable CI pipeline ([#710](https://github.com/stumpapp/stump/issues/710)) [[2184c69](https://github.com/stumpapp/stump/commit/2184c6943ca77d1ec809b5ac2603aebaaca74b10)]
- ✨ Support the alphabet filter ([#709](https://github.com/stumpapp/stump/issues/709)) [[8830ee1](https://github.com/stumpapp/stump/commit/8830ee17c85c9190b780f5934d32893249c63265)]

### Changed

- 💄 (expo): Add animating download button for books ([#944](https://github.com/stumpapp/stump/issues/944)) [[47c4496](https://github.com/stumpapp/stump/commit/47c44968458c70ffdb28d00413fc6edd9184d527)]
- ♻️ (expo): Use &#x60;Picker&#x60; component for settings pickers [[754f03d](https://github.com/stumpapp/stump/commit/754f03ded246a68c17cb86401c000f31ff42c111)]
- ♻️ Unify timestamps and improve localized formats ([#941](https://github.com/stumpapp/stump/issues/941)) [[34653e3](https://github.com/stumpapp/stump/commit/34653e372c81ab95ce636b7248287751df5d5e6b)]
- 🎨 Format localization files ([#936](https://github.com/stumpapp/stump/issues/936)) [[ed7d587](https://github.com/stumpapp/stump/commit/ed7d587f9b92ce734ef06f907f1b46dca3b98bfe)]
- 💄 (expo): Blurred Background Image ([#934](https://github.com/stumpapp/stump/issues/934)) [[d9bab82](https://github.com/stumpapp/stump/commit/d9bab822432f9ae5fe2d75dbdff4af8efa658b57)]
- 💄 (expo): Add missing &#x60;squircle&#x60; to smart list meta pills [[cd09ae4](https://github.com/stumpapp/stump/commit/cd09ae4135b352c2afff031a1ad0fe8e019cfe8c)]
- 💄 (expo):  Update table of contents ([#921](https://github.com/stumpapp/stump/issues/921)) [[68581d6](https://github.com/stumpapp/stump/commit/68581d6bb3377203725d3cf838b11985b3832d9b)]
- 🍱 (expo): Update OPDS search empty state to use artwork [[58bed60](https://github.com/stumpapp/stump/commit/58bed6091d1c356fbb4c65438a006dd9701d36c2)]
- ♻️ (expo): Refactor OPDS auth and loosen HTTP status checks [[8ad821a](https://github.com/stumpapp/stump/commit/8ad821a8e85c9d50d531d02e00ce070e957d7deb)]
- ♻️ Refactor epub page count logic ([#915](https://github.com/stumpapp/stump/issues/915)) [[dd400ac](https://github.com/stumpapp/stump/commit/dd400acb5a67a6d6dbdb2637942fa3ede7edbbd3)]
- 🔧 Fix &#x60;backfill.sql&#x60; script ([#912](https://github.com/stumpapp/stump/issues/912)) [[0b5314f](https://github.com/stumpapp/stump/commit/0b5314f6a5ddf2e60bce03265ccd187e0cc730d7)]
- 💄 (expo): Show status bar with controls ([#910](https://github.com/stumpapp/stump/issues/910)) [[51eb1da](https://github.com/stumpapp/stump/commit/51eb1da2b3c0b229a1338dca499a4131ba164e1e)]
- 💄 (expo): Hide epub controls after location change ([#908](https://github.com/stumpapp/stump/issues/908)) [[9ab06d3](https://github.com/stumpapp/stump/commit/9ab06d372ab05007ad08b751d5476e576b4d5479)]
- 🎨 Run &#x60;swiftformat&#x60; and add Swift-related extension [[eb4c125](https://github.com/stumpapp/stump/commit/eb4c1253d4c4f062ccf8124ce2af93abaa81acb8)]
- ♻️ (expo): Refactor error boundary to infer outdated server errors [[4adf406](https://github.com/stumpapp/stump/commit/4adf406d94c22f5beea3831678f5d03760af5402)]
- ♻️ (expo): Refactor OPDS routing to use tab navigation ([#901](https://github.com/stumpapp/stump/issues/901)) [[6b8889d](https://github.com/stumpapp/stump/commit/6b8889daf8c1cae7ea5c2db5dfdc1669f8d5f2c4)]
- ⬆️ Upgrade rust toolchain to &#x60;1.92.0&#x60; ([#887](https://github.com/stumpapp/stump/issues/887)) [[1019a56](https://github.com/stumpapp/stump/commit/1019a56d2a03d4c68f4b996285e1e6202856642e)]
- 💄 (expo): Update settings page design ([#877](https://github.com/stumpapp/stump/issues/877)) [[a45316b](https://github.com/stumpapp/stump/commit/a45316bb056cbb063f2b4ae0e47d7d316b68da1e)]
- 💄 (expo): New reader sheet design ([#874](https://github.com/stumpapp/stump/issues/874)) [[264497e](https://github.com/stumpapp/stump/commit/264497e638f4afc65e9328737aba59799ff59108)]
- 💄 Refresh web thumbnail and card components ([#870](https://github.com/stumpapp/stump/issues/870)) [[f148c64](https://github.com/stumpapp/stump/commit/f148c6491c4c5045167593aac97f36ead89c7959)]
- 💄 (expo): Softer footer animation and option to disable dismiss gesture ([#871](https://github.com/stumpapp/stump/issues/871)) [[c745101](https://github.com/stumpapp/stump/commit/c745101dea1d40de4f52b0e86479840264cbb9e6)]
- 🚨 Fix browser lints after merge with &#x60;experimental&#x60; [[4a9cdfc](https://github.com/stumpapp/stump/commit/4a9cdfc3a199ed32dc6e84209f3396ae3fafbbcb)]
- ⚡ (expo): Improve filter sheet performance [[bd247c7](https://github.com/stumpapp/stump/commit/bd247c72bdbf79434819a9d11405afcf133d214e)]
- 🚨 (expo): Fix React lints for ThumbnailPlaceholder [[1eb7812](https://github.com/stumpapp/stump/commit/1eb78125e2811a09fa5e31038cba68307ca49253)]
- 🍱 (expo): Additional mobile app artwork ([#863](https://github.com/stumpapp/stump/issues/863)) [[e43f3b2](https://github.com/stumpapp/stump/commit/e43f3b204878f58181797e3f4238cd6ef6dd8e71)]
- 🚨 Fix lints related to settings route hook [[ef13e35](https://github.com/stumpapp/stump/commit/ef13e352a4461505b9126cd0c3c11339de9244fb)]
- 🚨 Fix swift lint for streamer module [[75409ed](https://github.com/stumpapp/stump/commit/75409ed470a221226a08de5865e66c2480398901)]
- 🍱 (expo): Update owl artwork [[6a14f94](https://github.com/stumpapp/stump/commit/6a14f94962deff36b3fa3fca6b7f788fdbd9c9ef)]
- 💄 (expo): New library cards ([#856](https://github.com/stumpapp/stump/issues/856)) [[a7c31b6](https://github.com/stumpapp/stump/commit/a7c31b650c7484af7915b4f14c5b3d6786411f96)]
- ⚡ Improve smart list rendering performance ([#847](https://github.com/stumpapp/stump/issues/847)) [[541936a](https://github.com/stumpapp/stump/commit/541936abbdafd3bddf78f263fbada8346497ad73)]
- ⬆️ Fix vulnerabilities and upgrade dependencies ([#846](https://github.com/stumpapp/stump/issues/846)) [[b061e19](https://github.com/stumpapp/stump/commit/b061e1986c416fc128bf121a45c036f339cfa669)]
- 💄 (expo): New Series Cards ([#845](https://github.com/stumpapp/stump/issues/845)) [[2c2b495](https://github.com/stumpapp/stump/commit/2c2b4955664be0ef08a60c1f09dc22396a90756a)]
- 🔧 Change default verbosity level to &#x60;1&#x60; [[00f7a35](https://github.com/stumpapp/stump/commit/00f7a35c5c88fedcbecfe97172e94d41de28ea74)]
- ⬆️ Recreate &#x60;yarn.lock&#x60; file to fix issues [[c4e6719](https://github.com/stumpapp/stump/commit/c4e671923542b7ab2d21ba7dddb136ce093d52dc)]
- ♻️ (expo): New Perf Monitor Library ([#839](https://github.com/stumpapp/stump/issues/839)) [[1bdc8aa](https://github.com/stumpapp/stump/commit/1bdc8aadc26bebf406ed638779296f0cfd974242)]
- 🍱 (expo): Add owl artwork! [[21ae92f](https://github.com/stumpapp/stump/commit/21ae92f56049b9b3c658727a49ef0aac23fcd1cd)]
- ♻️ (expo): Improve edge-to-edge for OPDS screens [[f16a8a1](https://github.com/stumpapp/stump/commit/f16a8a130984a04c7f7d85441201072a5f6d6286)]
- ♻️ Refactor readium according to native editor lints [[24c425a](https://github.com/stumpapp/stump/commit/24c425ab2485b9b85dbba5e49a04379db574203c)]
- ⬆️ Update &#x60;react-native-screens&#x60; to fix iOS build [[1c0fbe0](https://github.com/stumpapp/stump/commit/1c0fbe027d49325595ee28ad79c74937bbf6959b)]
- ⬆️ Update &#x60;expo&#x60;, &#x60;expo-router&#x60;, and &#x60;@expo/ui&#x60; [[7f610ff](https://github.com/stumpapp/stump/commit/7f610ffd83916dcf637f7f3e5cc1ca63cdc84a5f)]
- 🚨 Fix all frontend lints and type-errors ([#798](https://github.com/stumpapp/stump/issues/798)) [[9e1bfe0](https://github.com/stumpapp/stump/commit/9e1bfe08634e101019f76840b05e34724efb3b4f)]
- 🚨 Fix remaining &#x60;clippy&#x60; lints and 🗑️ Remove deprecated code ([#787](https://github.com/stumpapp/stump/issues/787)) [[86fa0cd](https://github.com/stumpapp/stump/commit/86fa0cdba1e633a1f1a350b72e3aa18ad2b545e8)]
- ⬆️ Upgrade majority of Rust dependencies ([#784](https://github.com/stumpapp/stump/issues/784)) [[7e50eeb](https://github.com/stumpapp/stump/commit/7e50eebb76c9ea7ddcd0465f92dd74d594d0f098)]
- ⬆️ (expo): Upgrade &#x60;expo&#x60; SDK to 54 ([#782](https://github.com/stumpapp/stump/issues/782)) [[48bb9e1](https://github.com/stumpapp/stump/commit/48bb9e1ed4519c2690f21c1af9a941cd73ac7587)]
- 💄 (expo): UX Enhancements ([#770](https://github.com/stumpapp/stump/issues/770)) [[12b13db](https://github.com/stumpapp/stump/commit/12b13dbaea8b56dc119c0170e7942bad76a1b77a)]
- ♻️ Reshuffle the metadata fields into somewhat proper order ([#774](https://github.com/stumpapp/stump/issues/774)) [[fe14918](https://github.com/stumpapp/stump/commit/fe14918f9c2ecd8b195b2f6d1d68adc59e47292a)]
- ♻️ Refactor and fix page analysis operations [[2e3df4f](https://github.com/stumpapp/stump/commit/2e3df4f264a8bcf2690379c50f4992be18597dc8)]
- ⬆️ Upgrade &#x60;expo&#x60;, &#x60;react&#x60;, and &#x60;vite&#x60; ([#760](https://github.com/stumpapp/stump/issues/760)) [[1ece1e9](https://github.com/stumpapp/stump/commit/1ece1e97617d67e96a8d70daf6d3f1bbfbe5896a)]
- 💄 / ✨ (expo): Adjust some thumbnail styles and add on deck support ([#755](https://github.com/stumpapp/stump/issues/755)) [[e372bff](https://github.com/stumpapp/stump/commit/e372bffde291d770e590aa093737d8850494be82)]
- 💄 Scrollbar colours for Safari and Chrome and 🐛 fix dark epubjs theme ([#748](https://github.com/stumpapp/stump/issues/748)) [[0659a68](https://github.com/stumpapp/stump/commit/0659a683c59788b974421220deadfdcaffa7f6a7)]
- 💄 (expo): Fix chevron colors and misc padding [[b38ec27](https://github.com/stumpapp/stump/commit/b38ec273e95b858b5c8d7cca32863ff26acb188a)]
- ♻️ / ✨ (expo): A lot of mobile app changes ([#750](https://github.com/stumpapp/stump/issues/750)) [[2aea903](https://github.com/stumpapp/stump/commit/2aea90316e385379b6a6169b1b50e12197248fda)]
- 🎨 Update and tidy fonts ([#741](https://github.com/stumpapp/stump/issues/741)) [[69d5549](https://github.com/stumpapp/stump/commit/69d55496477845a572512b0ff4333867a9fc6629)]
- ♻️ Fix some lints and the benchmarks ([#729](https://github.com/stumpapp/stump/issues/729)) [[2f95923](https://github.com/stumpapp/stump/commit/2f95923f17face714a20c6e89ed6453ec05b5977)]
- ♻️ Refactor thumbnail generation to trim memory consumption ([#675](https://github.com/stumpapp/stump/issues/675)) [[e114b9d](https://github.com/stumpapp/stump/commit/e114b9dbf102b664e5795bdb4ef0b108de98b8ff)]
- ♻️ Refactor thumbnail generation to trim memory consumption ([#675](https://github.com/stumpapp/stump/issues/675)) [[84f9c8a](https://github.com/stumpapp/stump/commit/84f9c8adba916fec9dc07464b8646da0cb91568a)]
- ♻️ Refactor thumbnail generation to trim memory consumption ([#675](https://github.com/stumpapp/stump/issues/675)) [[b4a120c](https://github.com/stumpapp/stump/commit/b4a120c1fd079ba82a05554cac61d180fb57c7f8)]

### Fixed

- 🐛 (expo): Fix nested OPDS publication routing [[c13ea8c](https://github.com/stumpapp/stump/commit/c13ea8c814d4b50d58d39434e236811974a615bc)]
- 🐛 (expo): Fix parallel downloads [[d14d156](https://github.com/stumpapp/stump/commit/d14d156f0c9bf4e7a9d6fd1abcbeb2beef484041)]
- 🐛 (expo): Fix toc active chapter not highlighting ([#948](https://github.com/stumpapp/stump/issues/948)) [[3e01aff](https://github.com/stumpapp/stump/commit/3e01affe0c8e2c9bbf4abb7e7034ae7b99ac5a53)]
- 🐛 (expo): Fix alignment issues with picker in card rows [[edc382b](https://github.com/stumpapp/stump/commit/edc382b8093e4b035f4f7e9c1026088b3a58af92)]
- 🐛 (expo): Remove duplicate &#x60;numberOfPages&#x60; row [[98938bb](https://github.com/stumpapp/stump/commit/98938bb5109891919bf19c7c35f6741ac4ade9fe)]
- 🐛 Fix &#x60;cmdk&#x60; regressions after updating package [[0b2036f](https://github.com/stumpapp/stump/commit/0b2036f3b5e404c5818943f1d32ce0d3205af39f)]
- 🐛 Fix OPDS v2 serving of &#x60;numberOfPages&#x60; for media metadata [[819129e](https://github.com/stumpapp/stump/commit/819129efbf50f722db4639b4ff6da795f93f12e1)]
- 🐛 Fix invalid time errors [[ed955a5](https://github.com/stumpapp/stump/commit/ed955a5b9b3a2f77a454136ea196e6eb8f38031e)]
- 🐛 Fix language filtering in selector ([#940](https://github.com/stumpapp/stump/issues/940)) [[51676ee](https://github.com/stumpapp/stump/commit/51676ee9c484ae2a3a74385e13b8994ef3c43160)]
- 🐛 (expo): Add missing &#x60;elapsedSeconds&#x60; to &#x60;onReachedEnd&#x60; callback [[ef52ad3](https://github.com/stumpapp/stump/commit/ef52ad33e0d349ec45d82622725692d9720cf186)]
- 🐛 Tentative SQL fix for library/series stats [[69280f9](https://github.com/stumpapp/stump/commit/69280f9cc515f2b2c9ef16387c706fd4d2678158)]
- 🐛 Fix hover animations not working ([#932](https://github.com/stumpapp/stump/issues/932)) [[55e27aa](https://github.com/stumpapp/stump/commit/55e27aa79d317b5161534774f838c14bef244d87)]
- 🐛 (expo): Fix &#x60;isDownloading&#x60; state and OPDS download URLs [[280e4a0](https://github.com/stumpapp/stump/commit/280e4a03e6bfb7eed2ace2a961a4ac69aaf1e32c)]
- 🐛 Fix CLI args not overriding config [[1268968](https://github.com/stumpapp/stump/commit/1268968bf7ad333174bb07df790ee98d6d9976f2)]
- 🐛 (expo): Relax OPDS v1.2 link &#x60;rel&#x60; enum parsing [[0b339ac](https://github.com/stumpapp/stump/commit/0b339acd74bd801beab926b5d7a00256612a8840)]
- 🐛 (expo): Fix chapter name not setting for some ebooks ([#922](https://github.com/stumpapp/stump/issues/922)) [[fc41744](https://github.com/stumpapp/stump/commit/fc41744b43d097fcd055c28796ba0025bc89e63a)]
- 🐛 (expo): Decode search URL before construction [[b6e95d1](https://github.com/stumpapp/stump/commit/b6e95d1d34cbf64a72996760b0a1e261e8646309)]
- 🐛 (expo, ios): Fix permission error during import [[797b3f6](https://github.com/stumpapp/stump/commit/797b3f6fbe095e813719ccba867150bf506ed0aa)]
- 🐛 (expo): Use OPDS URLs without any trimming [[a617c73](https://github.com/stumpapp/stump/commit/a617c73e63cb5004b029df23875f80ebd5afc0fd)]
- 🐛 Fix epoch default for reading session &#x60;started_at&#x60; [[ed6cbad](https://github.com/stumpapp/stump/commit/ed6cbad4b92e9c5a7e856dd0521f74d2c451cee5)]
- 🐛 Fix series and library stats queries [[8ce6e6c](https://github.com/stumpapp/stump/commit/8ce6e6c53d84eaad451136ff1fbaafb90da77a52)]
- 🐛 Fix OPDS locator structure [[ce14309](https://github.com/stumpapp/stump/commit/ce14309018cb973e5926241beea88b1fb1d9f4fb)]
- 🐛 (expo, ios): Fix missing downloads after app updates [[a566f09](https://github.com/stumpapp/stump/commit/a566f09b74c0273332cf057b495174a39ae86f78)]
- 🐛 Use stored thumbnail first for series covers [[12e5669](https://github.com/stumpapp/stump/commit/12e566953fcc89b0fc8033a78bea677aef37ed4f)]
- 🐛 (expo): Fix stale form values in add/edit server form [[435a4a6](https://github.com/stumpapp/stump/commit/435a4a655072e74a5e6bc8274c6ada8465440c6c)]
- 🐛 (expo): Fix check URL button for OPDS connections [[ff55dfe](https://github.com/stumpapp/stump/commit/ff55dfe97f3fc3fa81eaff9ef3bba76f7c8bd3fe)]
- 🐛 Fix unlinked user preferences for managed accounts [[cf9526b](https://github.com/stumpapp/stump/commit/cf9526ba27811b402b26265ae3e77f13a9bbe752)]
- 🐛 (expo): Fix constrained width for Readium on tablets [[df9b1b1](https://github.com/stumpapp/stump/commit/df9b1b1fbc68ea588bd90159378a2f262d71ba8f)]
- 🐛 Fix incorrect type for OPDS progression &#x60;position&#x60; field [[7b2d19f](https://github.com/stumpapp/stump/commit/7b2d19fe7d44fc5003e67e3acb373c7a6ef0bebe)]
- 🐛 (expo): Fix template search string interpolation [[3bd44ac](https://github.com/stumpapp/stump/commit/3bd44ac608bbd2ee15b2dbfe1c12d4253f705d1e)]
- 🐛 (expo): fix table of contents on press navigation ([#905](https://github.com/stumpapp/stump/issues/905)) [[28c4176](https://github.com/stumpapp/stump/commit/28c4176eaf1738322454663b82114ca5116042f2)]
- 🐛 (expo, macOS): Fix add server button not responding [[c205cf9](https://github.com/stumpapp/stump/commit/c205cf976cbea57cf502cdb1b0ecf2abb4e2e77d)]
- 🐛 (expo): Improve end detection for ebooks [[295d2af](https://github.com/stumpapp/stump/commit/295d2afa92bac9a7ac28ec54f419c29c463c6393)]
- 🐛 (expo): Fix fractional book position rendering [[9a9f69d](https://github.com/stumpapp/stump/commit/9a9f69d836d89ff4cd81ee272cf54c21965cb247)]
- 🐛 (expo): fix premade themes grid on tablets ([#897](https://github.com/stumpapp/stump/issues/897)) [[df42fcf](https://github.com/stumpapp/stump/commit/df42fcf443806550644cd930b05fc25cee252361)]
- 🐛 (expo): Fix long press for download row menu [[0639ff8](https://github.com/stumpapp/stump/commit/0639ff864a7e4cdbd2a82b407d33fb9dd9c2443f)]
- 🐛 (expo): Use local Readium TOC whenever possible [[2a66b18](https://github.com/stumpapp/stump/commit/2a66b1811a9f1572ea052f8ecc74a11b12a99327)]
- 🐛 (expo): Fix &#x60;isComplete&#x60; not being sent for mobile ebooks [[4e61fdc](https://github.com/stumpapp/stump/commit/4e61fdcd6eac30c3d030b4d84ec498c7dbb43112)]
- 🐛 (expo): fix default stump server entry ([#893](https://github.com/stumpapp/stump/issues/893)) [[bd24b0d](https://github.com/stumpapp/stump/commit/bd24b0d72e11186aee01bb6b7a55f8d02dbefd34)]
- 🐛 Fix stale form ui ([#892](https://github.com/stumpapp/stump/issues/892)) [[c9af7fd](https://github.com/stumpapp/stump/commit/c9af7fd76efb167d1c62b969c3a8cec86af7b21a)]
- 🐛 (expo): Add disable dismiss gesture option to downloads ([#890](https://github.com/stumpapp/stump/issues/890)) [[03999d7](https://github.com/stumpapp/stump/commit/03999d71836fb316f1a2d74e7adea36c9068ebaf)]
- 🐛 (expo): Fix resolution of more relative URLs for OPDS ([#882](https://github.com/stumpapp/stump/issues/882)) [[88e72b3](https://github.com/stumpapp/stump/commit/88e72b3ae4cf25b83d8cab1e84bbbb2d4f4048db)]
- 🐛 (expo): Fix OPDS url in chapter section [[826e418](https://github.com/stumpapp/stump/commit/826e4186736c3c69411ee591e63f42bd056a02e8)]
- 🐛 (expo): Fix resolution of relative URLs with leading slash [[28f7d0e](https://github.com/stumpapp/stump/commit/28f7d0efb0aa46aa0bbf251077fe1691a4cbca26)]
- 🐛 (expo): Fix empty list message ([#876](https://github.com/stumpapp/stump/issues/876)) [[5303796](https://github.com/stumpapp/stump/commit/5303796479c5f84a1115ad322efeb50b83142674)]
- 🐛 Fix variable-sized cards for next in series [[72f6335](https://github.com/stumpapp/stump/commit/72f6335fd6926b077e909a390c1fd30b1a9fb850)]
- 🐛 Fix premature library creation ([#873](https://github.com/stumpapp/stump/issues/873)) [[62d84ac](https://github.com/stumpapp/stump/commit/62d84ac3e52710da6acb90b489d7d057d2fea4cc)]
- 🐛 (expo): Fix finicky native sheet [[47d9ea7](https://github.com/stumpapp/stump/commit/47d9ea7a4345437b90e5afb1d62742f10990d1c2)]
- 🐛 Fix &#x60;CreateLibraryForm&#x60; not updating ([#868](https://github.com/stumpapp/stump/issues/868)) [[c96aa56](https://github.com/stumpapp/stump/commit/c96aa56b08fb6a67f197311c9b3bf23b1145c989)]
- 🐛 (expo): Fix type error in SeriesStackedThumbnails [[7b67029](https://github.com/stumpapp/stump/commit/7b67029857b9111423805cf802f0fb45189585e6)]
- 🐛 (expo): Fix infinite state update wrt stale re-auth [[bca43f0](https://github.com/stumpapp/stump/commit/bca43f093b201701d93f839bd1021717d9cb258d)]
- 🐛 (expo): Remove &#x60;renderToHardwareTextureAndroid&#x60; on &#x60;BorderAndShadow&#x60; [[39ce052](https://github.com/stumpapp/stump/commit/39ce05227a964da21dd697ce5db86ef8ada1f9bf)]
- 🐛 (expo): Fix connect issues with user-installed certs ([#864](https://github.com/stumpapp/stump/issues/864)) [[1c0307c](https://github.com/stumpapp/stump/commit/1c0307c1999b2c8129254b6b532c766b02dafb6c)]
- 🐛 Fix OPDS pagination infinite loop caused by &#x60;next_page()&#x60; bug ([#860](https://github.com/stumpapp/stump/issues/860)) [[226d3a0](https://github.com/stumpapp/stump/commit/226d3a0e75761b72cce4f6ada80f01b7eea03d95)]
- 🐛 Fix metadata parsing for ComicInfo.xml with empty tags [[246bbf5](https://github.com/stumpapp/stump/commit/246bbf5ddefbc1091ddb6e30a0adda1c1eca0e7a)]
- 🐛 Fix book page grid race condition [[92f10bb](https://github.com/stumpapp/stump/commit/92f10bb71c59df004c13a9d65dceabb6cddafec7)]
- 🐛 Fix stale issues wrt number input in metadata editor [[124e7f9](https://github.com/stumpapp/stump/commit/124e7f9794a76048aa866c6640801bad445703bb)]
- 🐛 Fix inability to deselect permission in API key creation form [[a7c01ca](https://github.com/stumpapp/stump/commit/a7c01ca31592ec73f34bbab9c6d50a0509ae98cb)]
- 🐛 Fix breadcrumbs to use series &#x60;resolvedName&#x60; [[30a746d](https://github.com/stumpapp/stump/commit/30a746def3ce5822324ce9cbf141ccb55cb5361d)]
- 🐛 (expo): Fix React lifecycle issue from inline wrapper component [[67d3477](https://github.com/stumpapp/stump/commit/67d3477f2264307e09b9730658ad2d94edd16f46)]
- 🐛 Fix miscellaneous bugs and TODO comments [[74c729e](https://github.com/stumpapp/stump/commit/74c729ec03bad2e21b56781549bba4ce8d941437)]
- 🐛 Fix emailer device deletion [[225e473](https://github.com/stumpapp/stump/commit/225e473b129f38695252a4f9a0cc10d3f5e6ae3f)]
- 🐛 Fix scan options schema priority conflict [[da0462f](https://github.com/stumpapp/stump/commit/da0462fe9cdc8c401c92b5067662c86857640388)]
- 🐛 Fix role guards for settings pages [[9c34fd6](https://github.com/stumpapp/stump/commit/9c34fd6f0e96a51847fdaa9f460d0f9aad846020)]
- 🐛 Fix overly eager fetching for thumb generation job [[6f53b82](https://github.com/stumpapp/stump/commit/6f53b8227fda26d918b7429d91914635034d1df5)]
- 🐛 Add pagination links to OPDS v2.0 /series endpoint ([#853](https://github.com/stumpapp/stump/issues/853)) [[85f0560](https://github.com/stumpapp/stump/commit/85f0560f840e72cc11bee51e3badf96d1fc78944)]
- 🐛 Omit &#x60;__typename&#x60; in thumbnailConfig for library mutation [[6e65e67](https://github.com/stumpapp/stump/commit/6e65e67a06f5f661f7f2aa4b63726503dff652b6)]
- 🐛 (expo): Fix download item heights ([#840](https://github.com/stumpapp/stump/issues/840)) [[7570aaa](https://github.com/stumpapp/stump/commit/7570aaae6e58479126fd0781cabfd00521c4ffca)]
- 🐛 Fix library settings update not working [[c8e227e](https://github.com/stumpapp/stump/commit/c8e227eaab57a918cc2c8316ff8c93d45fdf2791)]
- 🐛 Fix smart list filter grouping not updating [[2ff4c51](https://github.com/stumpapp/stump/commit/2ff4c51c14cdc6d594e633a203d50eefabf8ad68)]
- 🐛 Fix smart list publication date column [[d90ca15](https://github.com/stumpapp/stump/commit/d90ca150dd2603f6033644960b2b00017fc2e447)]
- 🐛 Fix invalid tag creation clause from empty vec ([#838](https://github.com/stumpapp/stump/issues/838)) [[04d69d8](https://github.com/stumpapp/stump/commit/04d69d84f81942037fd6d4912d4dadcbb78d9252)]
- 🐛 Fix koreader session upsert ([#836](https://github.com/stumpapp/stump/issues/836)) [[142d89b](https://github.com/stumpapp/stump/commit/142d89bb0210c80cbdcfbe521c27c613b0fdce21)]
- 🐛 (expo): Fix asset resolution for Android [[db688da](https://github.com/stumpapp/stump/commit/db688da3cf2bdbc101d1e9e716fce6c813fe0011)]
- 🐛 (expo): Fix race condition when downloading ebook [[5de1134](https://github.com/stumpapp/stump/commit/5de1134aa7d4620f18d186b9db3f80c3d2924888)]
- 🐛 (expo): Fix splash of grey before animation on Android [[ffad7e6](https://github.com/stumpapp/stump/commit/ffad7e6f2e4c2339866cc0aa60ae1fd1baf50b6b)]
- 🐛 (expo): Fix OPDS presentation [[562d118](https://github.com/stumpapp/stump/commit/562d118e42a8240ead798b80c35f398e0a72a38c)]
- 🐛 (expo): Fix edit server to basic auth failing to save [[fc6932c](https://github.com/stumpapp/stump/commit/fc6932c86b99b0c4f86998610733791c1932827a)]
- 🐛 (expo): Fix OPDS login auth [[c9b3761](https://github.com/stumpapp/stump/commit/c9b37610831427260dbf65ee55d3d9f68ff73be6)]
- 🐛 Fix single-page EPUB file locator tracking [[1f79d7f](https://github.com/stumpapp/stump/commit/1f79d7fdc634d882cc2c6220db4b0b094f6bf44e)]
- 🐛 Fix upload input payload [[0c573da](https://github.com/stumpapp/stump/commit/0c573dae85d4673a21dfadf0b612713b69af5b64)]
- 🐛 Add missing fields to &#x60;MediaMetadataInput&#x60; [[6df598b](https://github.com/stumpapp/stump/commit/6df598bb262348466625c700c6664cf7058e5868)]
- 🐛 Fix &#x60;conn&#x60; usage when inside transaction block [[64478e0](https://github.com/stumpapp/stump/commit/64478e05de81c2342533cc11dcec66581676193a)]
- 🐛 Fix missing items for thumbnail selectors [[0360903](https://github.com/stumpapp/stump/commit/0360903a3d8a9e9d0b58dd2044902759f4facfa7)]
- 🐛 Fix elapsed read time not updating [[29b0223](https://github.com/stumpapp/stump/commit/29b0223fe062a021744ec255a7cf28d18746c862)]
- 🐛 (expo): fix reading timer memory leak ([#805](https://github.com/stumpapp/stump/issues/805)) [[bff6c20](https://github.com/stumpapp/stump/commit/bff6c20ca710083c34b3d623c7b9af9a044de398)]
- 🐛 (expo): Fix flash of white after certain router ops [[e6c06c9](https://github.com/stumpapp/stump/commit/e6c06c99b877477b532635932b27ad1190f6764b)]
- 🐛 Relax mime constraints for epub files [[e29246b](https://github.com/stumpapp/stump/commit/e29246b53f3a0786789ad1fe48eb84dc8004cdfa)]
- 🐛 fix android long press on server ([#803](https://github.com/stumpapp/stump/issues/803)) [[f2fb91e](https://github.com/stumpapp/stump/commit/f2fb91ef9f6f2f0686f2e20ccf9291bbff118e20)]
- 🐛 Fix navigation item visibility toggle [[05f611f](https://github.com/stumpapp/stump/commit/05f611fea48c685ef996e9367d215e2c31225f06)]
- 🐛 (expo): Fix reader settings background issues [[bb8c278](https://github.com/stumpapp/stump/commit/bb8c278fd2b375cec39a93994bb780f479dee68c)]
- 🐛 (expo): Fix filter sheets and clear filters [[7d07533](https://github.com/stumpapp/stump/commit/7d075337e97b92b8cdcc79640e2b77b183e6c96a)]
- 🐛 Fix: native switches for all ios versions and fix some browser issues ([#802](https://github.com/stumpapp/stump/issues/802)) [[6a84c01](https://github.com/stumpapp/stump/commit/6a84c0137c8499d10c91d242a68647e0165a9e5c)]
- 🐛 Fix thumbnail config form validation issues [[d1abe5c](https://github.com/stumpapp/stump/commit/d1abe5c4f7bfb332ea6caa871ab7020064a8107e)]
- 🐛 Fix API key copy for insecure protocols (i.e., http) [[9695905](https://github.com/stumpapp/stump/commit/9695905ffa7223af3f9d66e32e93ef4e216e4409)]
- 🐛 Fix &#x60;series.json&#x60; parsing when present [[df173e9](https://github.com/stumpapp/stump/commit/df173e9921a11ec151d2fd5f45687838da52c5a6)]
- 🐛 Support informed client downloads [[c68c930](https://github.com/stumpapp/stump/commit/c68c930b93259d5240117ac31b65b339ba8fba56)]
- 🐛 (expo): Fix invalid redirect after successful login auth [[30556a2](https://github.com/stumpapp/stump/commit/30556a2843c762f5dc265692108349536545e69c)]
- 🐛 Fix inability to change language [[bccabcf](https://github.com/stumpapp/stump/commit/bccabcf4f98ad04a9ee30308599750f6495eff91)]
- 🐛 (expo): Various small bug fixes ([#793](https://github.com/stumpapp/stump/issues/793)) [[2933270](https://github.com/stumpapp/stump/commit/2933270b1c95f94d68275eb8b4bee136e2548f06)]
- 🐛 (expo): Fix various RTL reader issues ([#786](https://github.com/stumpapp/stump/issues/786)) [[bdd7529](https://github.com/stumpapp/stump/commit/bdd7529d266005bef66e7d66e662dd5524c34ff8)]
- 🐛 Fix missing custom headers in expo requests [[c92ca11](https://github.com/stumpapp/stump/commit/c92ca114a506b0013fe708e3feacd0da9f4b058b)]
- 🐛 Fix hardcoded default for &#x60;defaultServer&#x60; instead of deriving it [[be26e67](https://github.com/stumpapp/stump/commit/be26e67172dff19ae8acd8515ce87b6a347832d7)]
- 🐛 Fix inability to remove string fields in metadata editors [[484ca04](https://github.com/stumpapp/stump/commit/484ca04dc211cd9eb803ccf9ce0036ffffe49f65)]
- 🐛 Fix series status enum not showing updates [[245bf96](https://github.com/stumpapp/stump/commit/245bf962fefe1c0df24401354058743f29dce348)]
- 🐛 Fix iOS 17+ readium render issues [[fbc410b](https://github.com/stumpapp/stump/commit/fbc410b5b0cbaaf36de3b151b30b4b5dd7011c97)]
- 🐛 Fix API key creation form date issues [[8755046](https://github.com/stumpapp/stump/commit/87550467617dc9fb0ed9d8d443b486cac89238c1)]
- 🐛 Fix library creation issue with tags [[209e291](https://github.com/stumpapp/stump/commit/209e2916c0d29e219cd1f893e0d5cc68ca506962)]
- 🐛 Fix OPDS page in v1.2 feeds ([#772](https://github.com/stumpapp/stump/issues/772)) [[073db70](https://github.com/stumpapp/stump/commit/073db70008e9c8b63b968c95b21e1ac9c4ab0da9)]
- 🐛 Fix misc mobile app bugs, support up next in image reader, fix extension in media names ([#767](https://github.com/stumpapp/stump/issues/767)) [[94f61a5](https://github.com/stumpapp/stump/commit/94f61a5cfbe79fb46cf5997d8a797ea1f7e5d910)]
- 🐛 fix inability to set paths with overlaps ([#756](https://github.com/stumpapp/stump/issues/756)) [[7e96c1a](https://github.com/stumpapp/stump/commit/7e96c1a3712a28cb72c0c5fad9cef481eed8a66b)]
- 🐛 Fix unmatched route for default server [[315eb9f](https://github.com/stumpapp/stump/commit/315eb9f8324aa33a08481163ec3e6d900105c87e)]
- 🐛 Fix keyboard covering input in add server sheet [[0bd436f](https://github.com/stumpapp/stump/commit/0bd436fce55641b3f243781c4fd419b77e83b77a)]
- 🐛 Fix OPDS reading on mobile app [[2d98f97](https://github.com/stumpapp/stump/commit/2d98f9753101320973b2f67bdf73c8cd6978bbfd)]
- 🐛 Fix inability to save library changes ([#754](https://github.com/stumpapp/stump/issues/754)) [[e01ed33](https://github.com/stumpapp/stump/commit/e01ed33f30db0d3d3254233d8ded55d2ed3afce5)]
- 🐛 Fix embedded ebook metadata parsing ([#752](https://github.com/stumpapp/stump/issues/752)) [[c2a13da](https://github.com/stumpapp/stump/commit/c2a13da0d5576bd43f1654659dd6c36a4ad29f71)]
- 🐛 Fix setting default reader settings ([#749](https://github.com/stumpapp/stump/issues/749)) [[bc41519](https://github.com/stumpapp/stump/commit/bc41519f01173458d2bdcca20505473a2c97ff77)]
- 🐛 Fix inability to set avatar ([#751](https://github.com/stumpapp/stump/issues/751)) [[c68b3e8](https://github.com/stumpapp/stump/commit/c68b3e8ebe03418d127aa474aac8712f328b1081)]
- 🐛 Fix infinite load for browse screen [[7c00741](https://github.com/stumpapp/stump/commit/7c00741036616130cbe262ee018c4c98f781243e)]
- 🐛 Fix arrow key for ebook RTL and fix press and hold for Safari Mac ([#746](https://github.com/stumpapp/stump/issues/746)) [[666be13](https://github.com/stumpapp/stump/commit/666be133b3fb3e6d602cd40d219ccf22541ca20a)]
- 🐛 fix auto scaling for image based reader ([#745](https://github.com/stumpapp/stump/issues/745)) [[16c9479](https://github.com/stumpapp/stump/commit/16c94792ea9add6e3eaeac3ada434bd133f43b07)]
- 🐛 Fix scrolled mode in ebook reader ([#744](https://github.com/stumpapp/stump/issues/744)) [[45fe089](https://github.com/stumpapp/stump/commit/45fe0894e97275d0ae6ad296fa5ef9d52c142d99)]
- 🐛 Fix: Allow press and hold on mobile browser ([#742](https://github.com/stumpapp/stump/issues/742)) [[b9398d3](https://github.com/stumpapp/stump/commit/b9398d3afaad60c394fdd72cb5a19c10fa2943fc)]
- 🐛 Fix Japanese epub text direction ([#740](https://github.com/stumpapp/stump/issues/740)) [[2e968f9](https://github.com/stumpapp/stump/commit/2e968f91c706380352874a63134b3f0fc525ea92)]
- 🐛 Fix epubjs flickering ([#739](https://github.com/stumpapp/stump/issues/739)) [[8d20dde](https://github.com/stumpapp/stump/commit/8d20dde7956d06cd59d246b895f55d102208ea13)]
- 🐛 (expo): Fix OPDS search and book settings [[98fcb3e](https://github.com/stumpapp/stump/commit/98fcb3e2706c0bb65ee9e7a4cb195ccc22295ba8)]
- 🐛 Enable &#x60;defer_foreign_keys&#x60; for backfill [[106deb3](https://github.com/stumpapp/stump/commit/106deb3b22ba7002ad13235b682ef58a94b1ef34)]
- 🐛 Misc &#x60;unstable&#x60; fixes ([#738](https://github.com/stumpapp/stump/issues/738)) [[0882b3f](https://github.com/stumpapp/stump/commit/0882b3fe6e1e09c47f322ddb1453e0ec7e85aa3c)]
- 🐛 Fix epub progress cache lag and misc other issues [[425886a](https://github.com/stumpapp/stump/commit/425886a6637eea20230db6f458dbf67ffb969515)]
- 🐛 Fix keep reading ordering [[1aae6e0](https://github.com/stumpapp/stump/commit/1aae6e07330109d5522e3de865812f20e6705fa3)]
- 🐛 Fix double epub.js render [[d9293e2](https://github.com/stumpapp/stump/commit/d9293e2982d9c327e7bc789d5637c56b28543e63)]
- 🐛 Include &#x60;percentage_completed&#x60; in conflict clause during update [[1772632](https://github.com/stumpapp/stump/commit/1772632e47907a809f7028bd64f41fbcd7824728)]

### Miscellaneous

- 🌐 Update translations ([#938](https://github.com/stumpapp/stump/issues/938)) [[407c3d8](https://github.com/stumpapp/stump/commit/407c3d87630f10af0005f5ef83789837c301a83b)]
- 🔀 Merge &#x60;experimental&#x60; into &#x60;nightly&#x60; ([#937](https://github.com/stumpapp/stump/issues/937)) [[5c2cdee](https://github.com/stumpapp/stump/commit/5c2cdeec9917a99678a6ed9f5f087e4fed77fbcd)]
-  Merge remote-tracking branch &#x27;origin/nightly&#x27; into experimental [[5f0170c](https://github.com/stumpapp/stump/commit/5f0170cfeee92b098c4071b8e2f500cea03ac78d)]
- 🌐 Update translations and support locales ([#929](https://github.com/stumpapp/stump/issues/929)) [[f1ec982](https://github.com/stumpapp/stump/commit/f1ec982566f077aa09b71926b92066426ff36b14)]
- 🌐 Add appearance settings to locale files ([#931](https://github.com/stumpapp/stump/issues/931)) [[32a64f4](https://github.com/stumpapp/stump/commit/32a64f4b6d40a2459981fbf2959c44fd54eacc60)]
-  Update Crowdin configuration file [[5678d3f](https://github.com/stumpapp/stump/commit/5678d3f7c607eed0ab7dee8bcff12dacab959a24)]
- 🌐 Update translations and support locales ([#929](https://github.com/stumpapp/stump/issues/929)) [[caa4a56](https://github.com/stumpapp/stump/commit/caa4a568866654cf0c07ceb84f97aea0b28453d1)]
- 🌐 Add appearance settings to locale files ([#931](https://github.com/stumpapp/stump/issues/931)) [[245bf85](https://github.com/stumpapp/stump/commit/245bf854cd2588f1eafd22bd723ec54c2ab9e4e6)]
-  Update Crowdin configuration file [[c84543d](https://github.com/stumpapp/stump/commit/c84543d639abd671d6b52b0248926be63e9ae871)]
-  Merge remote-tracking branch &#x27;origin/nightly&#x27; into experimental [[e11b30f](https://github.com/stumpapp/stump/commit/e11b30f1112d7dc5a5b73d89054acb435076f61b)]
- 🌐 Update translations ([#889](https://github.com/stumpapp/stump/issues/889)) [[c245af5](https://github.com/stumpapp/stump/commit/c245af541f3fba777a1e2cedf1a35aa73f56b3fd)]
-  Merge remote-tracking branch &#x27;origin/nightly&#x27; into experimental [[9f1fe4a](https://github.com/stumpapp/stump/commit/9f1fe4afa635a39d84e79a9b5c41ceec2d387c8e)]
- 🔀 Merge &#x60;experimental&#x60; into &#x60;nightly&#x60; ([#898](https://github.com/stumpapp/stump/issues/898)) [[cfc788d](https://github.com/stumpapp/stump/commit/cfc788d2dffa4afd09b324f17a093bedf03a8967)]
-  Merge remote-tracking branch &#x27;origin/nightly&#x27; into experimental [[81e43c8](https://github.com/stumpapp/stump/commit/81e43c85eff7837d22dc994e8a66abc90273da40)]
- 💩 (expo): Add custom &#x60;Look Up&#x60; action [[6f80dd7](https://github.com/stumpapp/stump/commit/6f80dd7959a8352799ce8fb700e9e5185b533762)]
- 📝 Clarify incompatibility errors [[ecad04b](https://github.com/stumpapp/stump/commit/ecad04b231550df70033fe44d643b6e7a756d6d7)]
- 📝 Update Codex in mobile docs [[e51b05d](https://github.com/stumpapp/stump/commit/e51b05dd29d8b5d3ef99459e1110dfb4b11a7b0d)]
- 🌐 Update translations ([#888](https://github.com/stumpapp/stump/issues/888)) [[73e8b24](https://github.com/stumpapp/stump/commit/73e8b24716a47fcfa1cbdbe96738a52dcdd49c3e)]
- 🌐 Update translations ([#815](https://github.com/stumpapp/stump/issues/815)) [[a609402](https://github.com/stumpapp/stump/commit/a60940288beaf16f7efb20c6cc0ed4b0eac74fbf)]
- 🔀 Merge &#x60;experimental&#x60; into &#x60;nightly&#x60; ([#851](https://github.com/stumpapp/stump/issues/851)) [[3e3060c](https://github.com/stumpapp/stump/commit/3e3060c66294ea65a6db60766b93f34e752fbe46)]
- 🔀 Merge &#x60;unstable&#x60; into &#x60;experimental&#x60; ([#852](https://github.com/stumpapp/stump/issues/852)) [[f838585](https://github.com/stumpapp/stump/commit/f8385850c5ee56c8e21428616017d65e35f3ba25)]
- 🔀 Merge remote-tracking branch &#x27;origin/experimental&#x27; into unstable [[b1652e1](https://github.com/stumpapp/stump/commit/b1652e1ce43f1f2543b0bde87871736ddb1571d0)]
- 🌐 Add localization strings for metadata-related permissions [[4a9ae06](https://github.com/stumpapp/stump/commit/4a9ae067a43806ac3fddbca7d2baa5a361179def)]
- 🥅 Add swift localized error messages [[492efd4](https://github.com/stumpapp/stump/commit/492efd4b6818d2e7e641b8ae43e7765c613be2ef)]
- 🩹 Port v1 epub API to v2 [[18891a8](https://github.com/stumpapp/stump/commit/18891a87aba5a980a26c20f5120ff0060175ae11)]
- 🩹 Fix docs site build [[075ed31](https://github.com/stumpapp/stump/commit/075ed31b4be37b710468f24658b4e343d9e0c1c9)]
- 📝 Add missing server options to the docs ([#857](https://github.com/stumpapp/stump/issues/857)) [[bf0bff8](https://github.com/stumpapp/stump/commit/bf0bff81010c8ae98291a53db8b5e80ae7003d91)]
-  Merge remote-tracking branch &#x27;origin/nightly&#x27; into experimental [[ede4cf5](https://github.com/stumpapp/stump/commit/ede4cf572b92861f5fc63c6f175d2ce9638f4a7e)]
- 📝 Adjust OIDC documentation [[af4cdd9](https://github.com/stumpapp/stump/commit/af4cdd9e3a0542cd9e69d88822e5f85f5f325175)]
- 🩹 Fix outdated schema [[9b1b9ad](https://github.com/stumpapp/stump/commit/9b1b9ad5de1a7c1504569c675ba1fb46c0e8fafa)]
- 🔀 Merge remote-tracking branch &#x27;origin/experimental&#x27; into unstable [[82f8c17](https://github.com/stumpapp/stump/commit/82f8c17354822ca5db812c9b5d6c8cfa5e0bcf5d)]
- 🔀 Merge remote-tracking branch &#x27;origin/experimental&#x27; into unstable [[c4a24f7](https://github.com/stumpapp/stump/commit/c4a24f7438349751235973418967bdce3504a8c5)]
- 📝 Update OIDC docs and small fixes ([#837](https://github.com/stumpapp/stump/issues/837)) [[3cbad6c](https://github.com/stumpapp/stump/commit/3cbad6c71021d82e2d5755efa0a5435df0d7a536)]
- 🔀 Merge remote-tracking branch &#x27;origin/experimental&#x27; into unstable [[910e999](https://github.com/stumpapp/stump/commit/910e9990c325f8f9038ef7fce1cece632ca91888)]
- 🚧 OIDC foundations ([#826](https://github.com/stumpapp/stump/issues/826)) [[1c276e5](https://github.com/stumpapp/stump/commit/1c276e5d3f49c672d1cf3ed1fbd91cc37ef925a0)]
- 💡 Add comment for better progression sync [[ff0eebb](https://github.com/stumpapp/stump/commit/ff0eebb037af1e97e255200347a3d436cd93faea)]
- 🔀 Merge pull request [#785](https://github.com/stumpapp/stump/issues/785) from stumpapp/breaking/sea-orm [[1d6e7af](https://github.com/stumpapp/stump/commit/1d6e7af57c255bc21e927865148962c3b637434c)]
- 📝 Adjust doc site banner [[162c0a7](https://github.com/stumpapp/stump/commit/162c0a712cb8cd6f9729cf5980f4cda00202280b)]
- 🔨 Add fix for backfill.sql [[f1f9e84](https://github.com/stumpapp/stump/commit/f1f9e84229d0cf6fe5c3cff0a3481b6b144f0c11)]
- 📝 Additional documentation updates ([#796](https://github.com/stumpapp/stump/issues/796)) [[eb6389a](https://github.com/stumpapp/stump/commit/eb6389a1cae3e947ce9ee4daece6ce14af7757aa)]
- 🧪 Fix failing tests throughout models crate [[25ffd16](https://github.com/stumpapp/stump/commit/25ffd1692627080f661bf88b10e519ca73a0c6f0)]
- 🧪 Fix compilation for linux-only unit test [[d647117](https://github.com/stumpapp/stump/commit/d64711729fccc9e2c0696e66b71789a7c6b8f793)]
- 📝 Update docs for migration procedure ([#790](https://github.com/stumpapp/stump/issues/790)) [[7881b22](https://github.com/stumpapp/stump/commit/7881b220c2887307cc4ab853cf5fb13b3a1bafc7)]
- 🔀 Merge remote-tracking branch &#x27;origin/experimental&#x27; into breaking/sea-orm [[7461e74](https://github.com/stumpapp/stump/commit/7461e744c79a0bb672fc2335b6fea742b6427f1a)]
- 🌐 Update translations ([#690](https://github.com/stumpapp/stump/issues/690)) [[6cfae27](https://github.com/stumpapp/stump/commit/6cfae270f1e379fcb6f5583a4ef0966ac1eb50ac)]
- 🩹 Temporary fix for smart list lifecycle issues [[779b6c2](https://github.com/stumpapp/stump/commit/779b6c28eb99fb5ce19c83d7084b9ffce63d34f5)]
- 📝 Update README.md to point to crowdin for translations ([#762](https://github.com/stumpapp/stump/issues/762)) [[da389e8](https://github.com/stumpapp/stump/commit/da389e810dc89344f5150efa2449cb56093e8802)]
-  comment out plugin [[bdaca6b](https://github.com/stumpapp/stump/commit/bdaca6b6ac5c16aec7f781c70f6e470703d6ee63)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into breaking/sea-orm [[4e10d30](https://github.com/stumpapp/stump/commit/4e10d30123b1c852d79a5a8c4cf010034daf45ef)]
- 🚧 Port WIP book club implementations ([#730](https://github.com/stumpapp/stump/issues/730)) [[b4a8221](https://github.com/stumpapp/stump/commit/b4a82211f7ba3fb395aff5aed6d48f36873753d3)]
- 🚧 WIP migration fixes and misc ([#722](https://github.com/stumpapp/stump/issues/722)) [[b9838cf](https://github.com/stumpapp/stump/commit/b9838cfeeed5af23cb9a91cfa9ec358847d8c119)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into breaking/sea-orm [[a1b7149](https://github.com/stumpapp/stump/commit/a1b71497df4e91217b3d8e162900494f01ca3dcd)]
- 🚧 Fix and refactor desktop app and experimental animated page reader ([#720](https://github.com/stumpapp/stump/issues/720)) [[f97f568](https://github.com/stumpapp/stump/commit/f97f568179694f598a4ed2644d92d063320608aa)]
- 🚧 Port core events and support refresh tokens ([#717](https://github.com/stumpapp/stump/issues/717)) [[996ae98](https://github.com/stumpapp/stump/commit/996ae98d1615310c182c3e08968fd0d4bae14d42)]
- 🚧 Port mobile app ([#712](https://github.com/stumpapp/stump/issues/712)) [[b07b351](https://github.com/stumpapp/stump/commit/b07b3512d8f4d637cbe9b545a495b57faaa6495d)]
-  Merge remote-tracking branch &#x27;origin/experimental&#x27; into breaking/sea-orm [[069c336](https://github.com/stumpapp/stump/commit/069c336993e70f552c1ec9e0de962d27a62dd9b6)]
-  add note for later [[745c729](https://github.com/stumpapp/stump/commit/745c72904b74c4afbcfcfbdbd8cf86e38d8f539f)]
-  Add migrations ([#701](https://github.com/stumpapp/stump/issues/701)) [[97d4bc8](https://github.com/stumpapp/stump/commit/97d4bc8f83a2d93e846bef355ccbfce3da984e4b)]
-  Merge remote-tracking branch &#x27;origin/experimental&#x27; into breaking/sea-orm [[3f35629](https://github.com/stumpapp/stump/commit/3f3562914332c9249d7b1909885fb6b0bc5879ff)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into breaking/sea-orm [[5a92bbe](https://github.com/stumpapp/stump/commit/5a92bbe676b468fe8cc2db19da1c74afee0e82f7)]
-  Fixed finished count query to include user_id [[78411ab](https://github.com/stumpapp/stump/commit/78411ab022f39222729df5e412921984318b3992)]
-  Merge branch &#x27;breaking/sea-orm&#x27; of github.com:stumpapp/stump into add_series_count_data_loaders [[82d472a](https://github.com/stumpapp/stump/commit/82d472aedb66ded96790ee7a386c3883b8ad4da9)]
- 🔪 ([#691](https://github.com/stumpapp/stump/issues/691)) [[60fd20c](https://github.com/stumpapp/stump/commit/60fd20c11930d658bcf6145ac2140884533a33b3)]
-  Fix for series finished count query [[faa0475](https://github.com/stumpapp/stump/commit/faa04750f479dabdbeb2084085e31f53ae8cb628)]
-  Adding data loaders for series count and finished count [[9209e9a](https://github.com/stumpapp/stump/commit/9209e9a60c2b7382caab66d8989df8f12444d228)]
- 🚧 Migrate book management and thumbnail selectors ([#688](https://github.com/stumpapp/stump/issues/688)) [[f9cd412](https://github.com/stumpapp/stump/commit/f9cd41268fa78775aa3ad8a654fa187d8f07155e)]
-  improve filter experience slightly [[884b06f](https://github.com/stumpapp/stump/commit/884b06f659ebb7d4102b9aa70ca725b4587c9984)]
-  fix merge issues [[5c4c27e](https://github.com/stumpapp/stump/commit/5c4c27e9044a3bc77376c51e1eea55f1b740294c)]
-  Merge remote-tracking branch &#x27;origin/experimental&#x27; into breaking/sea-orm [[24c6be0](https://github.com/stumpapp/stump/commit/24c6be0ae7be39f2dde30742889f33409d4959ed)]
- 🚧 Migrate top bar and navigation arrangement ([#678](https://github.com/stumpapp/stump/issues/678)) [[654b70f](https://github.com/stumpapp/stump/commit/654b70f8d30e0d575f29d6ed9fee41d4cccc346e)]
-  Fixing creating librarys based on collections [[33a6804](https://github.com/stumpapp/stump/commit/33a680494b30017fde227105e2b02b6cf50694f2)]
-  Merge remote-tracking branch &#x27;darby/sea-orm/various-fixes&#x27; into breaking/sea-orm [[a93814a](https://github.com/stumpapp/stump/commit/a93814afeba903e43057615eea7c6518fb8cc33d)]
-  Merge remote-tracking branch &#x27;darby/sea-orm/books-filters&#x27; into breaking/sea-orm [[85d1fbb](https://github.com/stumpapp/stump/commit/85d1fbb3cc6cca4bd80e831e44c7a7dcdada6b24)]
-  Adding table support for library series, library books, and series book scenes [[4291b98](https://github.com/stumpapp/stump/commit/4291b98ade93826c7e5542344f13611249e9f1a3)]
-  Adding table support for book search scene [[f240d2b](https://github.com/stumpapp/stump/commit/f240d2b0964216c7cc2edd221839fd4d6a0551f9)]
-  Adding table support for library series, library books, and series book scenes [[183e4f2](https://github.com/stumpapp/stump/commit/183e4f26e30c44ddf0b9cff4adb99a12fa26099e)]
-  Adding table support for book search scene [[1d70222](https://github.com/stumpapp/stump/commit/1d70222586821878e7134a825835ba013b55af4a)]
-  Fixing default ordering for media pages [[d010620](https://github.com/stumpapp/stump/commit/d010620850f9963f8f4d0df103082e18246f3a29)]
-  Fixing default ordering for media pages [[9adf6bf](https://github.com/stumpapp/stump/commit/9adf6bfb8799ec34008edbeb75f72e1bf0786b85)]
-  Using json for filters url param [[52f39a1](https://github.com/stumpapp/stump/commit/52f39a1381d495706a65ffc6c1ec8ef0b7e7e271)]
-  Using json for filters url param [[c50a7a7](https://github.com/stumpapp/stump/commit/c50a7a733a303f35275ba52cd6b03de204a378f6)]
-  Fixing user preferences usage [[58cb797](https://github.com/stumpapp/stump/commit/58cb79753cb5f5310d39fcbec0abf6cb595defb1)]
-  Fixing thumbnail config default [[e0960d5](https://github.com/stumpapp/stump/commit/e0960d5d55368a15d1b5791d5e2488b57ed294d6)]
-  Adding filtering and order by to series books scene, library books scene, and library series scene. [[541c162](https://github.com/stumpapp/stump/commit/541c16277bf7ba3e51340a76e0b9970f82deeb70)]
-  run cargo clippy [[6b3d987](https://github.com/stumpapp/stump/commit/6b3d98731fc6da150d028aaf06baca5c84c10883)]
-  Cleaning up which metadata to show on book overview header [[c008100](https://github.com/stumpapp/stump/commit/c0081000d3bd31935913ef59d1dd9c24234d37ee)]
-  Formatting graphql client code [[d647ebc](https://github.com/stumpapp/stump/commit/d647ebcdecef6ea1aff12e4e30ee2b2a81ada959)]
-  Cleaning up which metadata to show on book overview header [[7c7afe9](https://github.com/stumpapp/stump/commit/7c7afe9de540bed35923924b6ae081964610a5cb)]
-  Updating smartList filter names to camel case [[95b75bc](https://github.com/stumpapp/stump/commit/95b75bcd072d8525062e75f2e58f16e7079d46c3)]
-  Fixes after code review [[d14c6dc](https://github.com/stumpapp/stump/commit/d14c6dc8eae761c9d94bd35a6acf8ecaa49888ab)]
-  Migrating smart lists to graphql [[2afb606](https://github.com/stumpapp/stump/commit/2afb6068fbb84a075a0f94b78aed85e793822309)]
-  fix cache issues wrt job refreshing on client [[8dcd5e8](https://github.com/stumpapp/stump/commit/8dcd5e8dee33f6928e23ea49f58a8a1ae7feeb85)]
- 🚧 Migrate settings pages ([#666](https://github.com/stumpapp/stump/issues/666)) [[751d52a](https://github.com/stumpapp/stump/commit/751d52a2235a3377b1e415bc8f5883dc33d90e4e)]
- 🚧 Migrate library creation and management ([#665](https://github.com/stumpapp/stump/issues/665)) [[8b9b678](https://github.com/stumpapp/stump/commit/8b9b6783234a0db69eee92362a473772d57b1f2a)]
-  Merge remote-tracking branch &#x27;darby/sea-orm/media-filtering&#x27; into breaking/sea-orm [[9f22693](https://github.com/stumpapp/stump/commit/9f22693e3dac49bfea7f889191bf39439d558e15)]
-  Merge remote-tracking branch &#x27;darby/sea-orm/migrate-smart-lists&#x27; into breaking/sea-orm [[324cf50](https://github.com/stumpapp/stump/commit/324cf500c9566b678ffa0e4d8290311428f493e2)]
-  Fixing prefetch invalidation for book search scene [[b280942](https://github.com/stumpapp/stump/commit/b2809426da283cabfcee89d8fc5aa381a5346a9e)]
-  Fixing reading status filter [[afb7cb7](https://github.com/stumpapp/stump/commit/afb7cb75e78e60018c13c510f2633cabb69e27b3)]
-  Changing new graphql based order by to more closely mwatch api v1 code. Added filtering support for graphql media queries [[c348e1c](https://github.com/stumpapp/stump/commit/c348e1c6aa646330ddbccaa24b2a9b88db815de8)]
-  Merge branch &#x27;breaking/sea-orm&#x27; of github.com:stumpapp/stump into sea-orm/migrate-smart-lists [[7ed7395](https://github.com/stumpapp/stump/commit/7ed739577ebd754e6e3b809801d036569f326e31)]
-  Adding smart list graphql apis [[041bfab](https://github.com/stumpapp/stump/commit/041bfabafe9dedbc1947bfe865a967d1ffcd9b44)]
-  Smart list apis in graphql [[4d849d9](https://github.com/stumpapp/stump/commit/4d849d9e845881846d4dcb640d72d8282540d5c6)]
-  wip: library management, large ass diff [[f142a34](https://github.com/stumpapp/stump/commit/f142a340aec1f27c7e6cd773b0c511a118d7b9b4)]
-  wip: library books [[d076f88](https://github.com/stumpapp/stump/commit/d076f8840a5b5644deea2147cbdad9bab432aa69)]
-  Clean up passing order to prefetch [[77d6a80](https://github.com/stumpapp/stump/commit/77d6a80552a69d3a952f0a022e73918e0538ac52)]
-  Fix epub reader [[60430bb](https://github.com/stumpapp/stump/commit/60430bb7b0e63dd1ae1762bfec60520d5f795685)]
-  Switch book overview and books after cursor to use BookCard [[dc956b5](https://github.com/stumpapp/stump/commit/dc956b592fe91aa1a0d832f95f81fd9ea4345476)]
-  Removed optional chaining in Bookcard [[966f22c](https://github.com/stumpapp/stump/commit/966f22c94981fb14012b12b4c7cad939a871e23d)]
-  Using BookCard for BookGrid [[a5cfcba](https://github.com/stumpapp/stump/commit/a5cfcba4c9daf44e28f7ecd67067c9fe8f0e5783)]
-  Renaming URLOrderBy to URLMediaOrderBy [[df8c413](https://github.com/stumpapp/stump/commit/df8c41339511087b2732e4931910a6892b4942a5)]
-  Adding placeholder for BookTable on book search [[56252a7](https://github.com/stumpapp/stump/commit/56252a71d3112cbe2af1b6f05ee398f67cda6982)]
-  Migrating book search to graphql [[f0599f5](https://github.com/stumpapp/stump/commit/f0599f567fb206b4c27e2eea67bdda1400387304)]
-  omg, fragments? [[f5b3ed8](https://github.com/stumpapp/stump/commit/f5b3ed8ddafd014941653e86d958621e269e6915)]
-  wip: continue library layouts [[8efed57](https://github.com/stumpapp/stump/commit/8efed57786236643e6332cfa5425d7a6b88c2ae2)]
-  wip: library layout [[409fad9](https://github.com/stumpapp/stump/commit/409fad94da588f005aec57355e5fdfa8973b6944)]
-  libraries sidebar [[795766a](https://github.com/stumpapp/stump/commit/795766abc89005271fb5131aa66d99913e50bded)]
-  wip: libraries sidebar [[1afa883](https://github.com/stumpapp/stump/commit/1afa883420645c236f500122d7b6450d5a26b156)]
-  misc nits [[04844f2](https://github.com/stumpapp/stump/commit/04844f2bc3d02709d9442699760d0eaecab7b825)]
-  Moving invalidateGraphQLQuery back to TODO [[b27e511](https://github.com/stumpapp/stump/commit/b27e511066720493c78d7358b53f026d4822cfbb)]
-  Migrating to use &#x60;graphql&#x60; for email sending and book completion [[03f02cb](https://github.com/stumpapp/stump/commit/03f02cb8572bdcaf5f49101a303ef69ef3d63b41)]
-  Merge branch &#x27;sea-orm/react-query-gql&#x27; of github.com:stumpapp/stump into sea-orm/react-query-gql [[f4ad0b5](https://github.com/stumpapp/stump/commit/f4ad0b540c0de5147e700abb62205e1942f5b5d0)]
-  wip: sidebar [[d4712ec](https://github.com/stumpapp/stump/commit/d4712ece0823551b309266b865f50488ba089d7f)]
-  Migrating epub reader to graphql [[f712700](https://github.com/stumpapp/stump/commit/f7127004d3832af9acd3b8701393cdde1ab42ec5)]
-  fix fragment usage [[4b834df](https://github.com/stumpapp/stump/commit/4b834df44b503faea085b4d7f88be7167d9cd57b)]
-  Migrating book header schene to graphql [[2a34997](https://github.com/stumpapp/stump/commit/2a3499785c6382ac2a2ca1646093c78d76af23e0)]
-  book reader changes from lunch [[2f0fc43](https://github.com/stumpapp/stump/commit/2f0fc43a1986073ecd02e444c3d13026ba7f3da5)]
-  Switching from cargo watch to bacon [[d26bec9](https://github.com/stumpapp/stump/commit/d26bec942896294ecc90c843cb03bb3c94763d8d)]
-  wip: book reader scene [[780160c](https://github.com/stumpapp/stump/commit/780160c029ad05fc657b17bac20c064d0202daca)]
-  run graphql gen [[402e404](https://github.com/stumpapp/stump/commit/402e404b1b9d2d987324e8f81a0958a3b1c9cf95)]
-  comment out prehook schema check [[1bd6644](https://github.com/stumpapp/stump/commit/1bd66440fd8b4334614fb7651d3ced34e732d305)]
-  small refactor [[ed8c7ed](https://github.com/stumpapp/stump/commit/ed8c7edd40df2aea3e5933f47ddec608515026c5)]
-  Adding support for #[ordering(skip)] [[1169059](https://github.com/stumpapp/stump/commit/1169059b337b5ce83f4c4dbb985f353fbc9c34d5)]
-  Fixes for order by for media with metadata. [[02ba588](https://github.com/stumpapp/stump/commit/02ba58858ceefc10b4c568f43c96a3cba83db4a4)]
-  Simplifying order by structs a bit [[d590f80](https://github.com/stumpapp/stump/commit/d590f804f05b5628285e623a9d1042b08920a46c)]
-  Basic support for typed order by [[8596192](https://github.com/stumpapp/stump/commit/8596192cbea98ad8caa8796d601e6669e02e6b7d)]
-  Basic support for typed order by [[c17b2d0](https://github.com/stumpapp/stump/commit/c17b2d0d53b390e9958c7de916abc8706ef43cd3)]
-  wip: more schema stuff [[caa4b23](https://github.com/stumpapp/stump/commit/caa4b23c030dcea59fed239e292ba501d1f9b006)]
-  Adding precommit hook for graphql schema generation [[3867443](https://github.com/stumpapp/stump/commit/386744348aebf0b72df5ea94da802167c515f8b9)]
-  wip: more filters [[dc23b53](https://github.com/stumpapp/stump/commit/dc23b530f075dd422bbdffa9e886160603c0992b)]
-  Merge remote-tracking branch &#x27;darby/sea-orm/add-event-to-graphql&#x27; into sea-orm/react-query-gql [[6673f49](https://github.com/stumpapp/stump/commit/6673f4908fac1a3a0eed3e660e58f26183e68e96)]
-  Merge remote-tracking branch &#x27;darby/sea-orm/add-log-filters&#x27; into sea-orm/react-query-gql [[ba68e2e](https://github.com/stumpapp/stump/commit/ba68e2e0b79b086185b08adf2844a16760beba75)]
-  wip: smart filtering schema changes [[7ac0e8d](https://github.com/stumpapp/stump/commit/7ac0e8d461d1dfc7cb53195ba3bda9a337af7c4a)]
-  Adding back external job output [[9543026](https://github.com/stumpapp/stump/commit/954302656570201567c040923bb7995ba14f9f4e)]
-  Adding graphql subscription for event [[7328a75](https://github.com/stumpapp/stump/commit/7328a75bc4726892d002134193e6650d1977e679)]
-  Adding filter for log delete [[8686d54](https://github.com/stumpapp/stump/commit/8686d541a0ddeee6a5124626559a887bd86e06e2)]
-  Adding filters for query log [[b8ffd7b](https://github.com/stumpapp/stump/commit/b8ffd7b98be29886c0c7379d858b6e86692a3b10)]
-  change name of query [[a07c46e](https://github.com/stumpapp/stump/commit/a07c46e064c2985168a32aa38d0727a1ed4422e1)]
-  wip: graphql-compatible smart filtering [[d92e944](https://github.com/stumpapp/stump/commit/d92e944cabdec22a61670d0b5f9d9b66675b0eda)]
-  improve prefetching [[206b608](https://github.com/stumpapp/stump/commit/206b6087d91ac9cb9fee868d3c2156aff9e043be)]
-  wip: series file explorer and misc fixes [[0295d71](https://github.com/stumpapp/stump/commit/0295d716ba72fd902a9c6f32d32265245a3e2658)]
-  Merge remote-tracking branch &#x27;darby/sea-orm/graphql-emailer&#x27; into sea-orm/react-query-gql [[61f43af](https://github.com/stumpapp/stump/commit/61f43af1f0e67b7d73abda033ee00b8aea37b7ff)]
-  Adding emailer mutation graphql [[79d5b87](https://github.com/stumpapp/stump/commit/79d5b873b811b8b81da9e01f675628a72a9935ba)]
-  more prefetching [[27949ce](https://github.com/stumpapp/stump/commit/27949ce14eed9f762d881518c458c76ad7acc360)]
-  wip: series books pagination [[dd14ad3](https://github.com/stumpapp/stump/commit/dd14ad3ea9701e610a345dc29042b8b4a6a33a83)]
-  Adding config graphql api [[c6fbbb2](https://github.com/stumpapp/stump/commit/c6fbbb289c77b7716a37c1957cd2dd44a6ccee91)]
-  Adding config graphql api [[5aec83d](https://github.com/stumpapp/stump/commit/5aec83d1e347653765fbe62dd19574f5f8849d36)]
-  Merge remote-tracking branch &#x27;darby/sea-orm/add-notifier-impls&#x27; into sea-orm/react-query-gql [[fb3fcda](https://github.com/stumpapp/stump/commit/fb3fcda7c536ea96ba0229eb8bcba05b06d3669c)]
-  wip: series routes [[8988485](https://github.com/stumpapp/stump/commit/89884859f9ab613ba456b9cb961d38f956efe8c6)]
-  support subscriptions [[386c943](https://github.com/stumpapp/stump/commit/386c9438f87c1663b48d7d27e2fd47b642eb1213)]
-  * Add graphql API for API keys * use encrypt string from core for notifier [[69a5892](https://github.com/stumpapp/stump/commit/69a5892b4a6606525a198e9c64d7d61fc548cc06)]
-  push up loading equivalent changes from rq [[3030ae7](https://github.com/stumpapp/stump/commit/3030ae7312dbe9b9213f6a3c098c0b4f17620fd8)]
-  wip: rough out rq impl [[a77c1f2](https://github.com/stumpapp/stump/commit/a77c1f2b458f8182d2b344cea801d7432d544cb1)]
-  save place after lunch [[ebfa4a9](https://github.com/stumpapp/stump/commit/ebfa4a9cfee86b31c55d6d74596ee48be6da2d4b)]
-  FIX? fuck me this is so stupid [[3fcb0e1](https://github.com/stumpapp/stump/commit/3fcb0e15ab8494d8b85b391ebb07cefe34eccb6e)]
-  Fixing unit tests [[ae2d888](https://github.com/stumpapp/stump/commit/ae2d888ea3420900b9dcdab0e68acaf85fa9eac3)]
-  Merge branch &#x27;sea-orm/relay&#x27; of github.com:stumpapp/stump into sea-orm/add-notifier-impls [[4109746](https://github.com/stumpapp/stump/commit/41097467b4e9cf1b245b57fab9581c4d0c503be5)]
-  Adding notifer impls for graphql [[6ce551a](https://github.com/stumpapp/stump/commit/6ce551aa661e4bd2910719c3e2d540a8f4ee242c)]
-  apollo suspense actually sucks [[3e2a866](https://github.com/stumpapp/stump/commit/3e2a866dec38d81349d3365bfaeb663dc0f6e9e4)]
-  Adding more user mutation impls for graphql [[9a0d429](https://github.com/stumpapp/stump/commit/9a0d429b0e0af1f92adcb9b8bdebf02232bb6f5f)]
-  oops [[a41579f](https://github.com/stumpapp/stump/commit/a41579fe123ed5142756e92d120e414d8dd8d45c)]
-  default not working? [[0bf5457](https://github.com/stumpapp/stump/commit/0bf5457573c83934a62cb369fd06d791573e0bf7)]
-  woof, wip book overview [[37a9700](https://github.com/stumpapp/stump/commit/37a9700a137b0c1924140f5009e3789719f50968)]
-  fix auth screen [[9ae5244](https://github.com/stumpapp/stump/commit/9ae5244b75d71fa59ead41e147bd1c048e8f6ec8)]
-  wip: fix home scene [[70f8916](https://github.com/stumpapp/stump/commit/70f891619dd8f8dbdf8c40af436d9975c57a9b0c)]
-  wip: fix home scene [[e6a9bf2](https://github.com/stumpapp/stump/commit/e6a9bf2a0782303ba00729d6f63cf98ac160f491)]
-  hmm [[8faa7bb](https://github.com/stumpapp/stump/commit/8faa7bb3a1998daf325c697a052b1c3a84768ae7)]
-  fucking around [[5ba0a48](https://github.com/stumpapp/stump/commit/5ba0a48fa24dbf2c7d8aaae32a14dfcf16c5c793)]
-  ... [[84fe442](https://github.com/stumpapp/stump/commit/84fe4427cd00e7527762c5e787ff6456d9532e26)]
-  fuck me [[8beee31](https://github.com/stumpapp/stump/commit/8beee313b47fd36494412afe32281903d94dcb0d)]
-  WOOF [[286a9d3](https://github.com/stumpapp/stump/commit/286a9d36cdf9240751d80ec95a111f4c5598fbc8)]
-  wip: rewrite arrangement api, start porting stuff [[4b267a1](https://github.com/stumpapp/stump/commit/4b267a1cb0428ed3363f651bf20d034f50ca4dd8)]
-  wip: bump api verison [[c175cc0](https://github.com/stumpapp/stump/commit/c175cc025fb152fa682bc1bf37daeffc2b716130)]
-  Merge branch &#x27;breaking/sea-orm&#x27; into sea-orm/relay [[08b2e79](https://github.com/stumpapp/stump/commit/08b2e79c0872ebf438b736f1bf81d0fb5c2cb140)]
- 🚧 Port RESTful APIs to v2 ([#645](https://github.com/stumpapp/stump/issues/645)) [[7ebeda7](https://github.com/stumpapp/stump/commit/7ebeda7f5eca77c577a10e8a81172738ed8cbcfe)]
-  wip [[1075ad9](https://github.com/stumpapp/stump/commit/1075ad986c842ac97e6a39cf26a41413e8425c70)]
-  untested age restriction added [[06b8530](https://github.com/stumpapp/stump/commit/06b8530d95388109d36958163a3cd7f8b48bc01c)]
-  Merge branch &#x27;breaking/sea-orm&#x27; into sea-orm/relay [[9650493](https://github.com/stumpapp/stump/commit/9650493be79a9c8b94dab8853c2cc4198e5e77f4)]
-  wip [[3eafa22](https://github.com/stumpapp/stump/commit/3eafa228722836d1cc334acd5db12b2ef80f31e8)]
-  Adding login-activity and create_user graphql apis [[276b4d0](https://github.com/stumpapp/stump/commit/276b4d0110cac1f0171afc3459a0de623d99327b)]
-  Adding login-activity and create_user graphql apis [[1ac56c3](https://github.com/stumpapp/stump/commit/1ac56c330e3fdcc9e02b41cb373b82597ce3910d)]
-  Merge branch &#x27;breaking/sea-orm&#x27; of github.com:stumpapp/stump into breaking/sea-orm-more-changes [[c2a5c0d](https://github.com/stumpapp/stump/commit/c2a5c0d6929753774dbc7a72938c6f9e1d6c6bb3)]
-  Adding update media progress, and unit testing graphql apis [[b4ccd4d](https://github.com/stumpapp/stump/commit/b4ccd4dd9ec7bf809d8213458844c202e6c2352a)]
-  wip: setup codegen and relay deps [[7a485f0](https://github.com/stumpapp/stump/commit/7a485f0b6adaa6ec74fbcae1a4313c8608638bb2)]
-  wip: todo list [[9dc75f7](https://github.com/stumpapp/stump/commit/9dc75f78c4661c4de304cfb1e5511b8b58614036)]
-  wip: more dataloaders [[99f9eae](https://github.com/stumpapp/stump/commit/99f9eae5280a67e446831a89bdc5051998246318)]
-  * Adding pretty assertions to sea-orm entity unit tests * moving library_hidden_to_user query to the entity [[8860c3e](https://github.com/stumpapp/stump/commit/8860c3ee937678a3cdc01a7582f921782c9977fd)]
-  Adding unit tests for series and media entities [[22b1d2a](https://github.com/stumpapp/stump/commit/22b1d2a9186ebbe3dd94750d2d0b547c0fa67b70)]
-  Merge branch &#x27;breaking/sea-orm&#x27; of github.com:stumpapp/stump into breaking/sea-orm-entity-unit-tests [[9cd6f9b](https://github.com/stumpapp/stump/commit/9cd6f9b61d45ad0b9136a5ec4baa5852d304dc42)]
-  Switching to original epub-rs repo. - Fix for old prisma logic to work for new epub-rs - Fix for updating reading session - Adding unit tests for malformed epub files [[b75e902](https://github.com/stumpapp/stump/commit/b75e902870d1155f425fc487b2a19ee2c38c3519)]
-  Merge remote-tracking branch &#x27;darby/breaking/sea-orm-entity-unit-tests&#x27; into breaking/sea-orm [[b3a5369](https://github.com/stumpapp/stump/commit/b3a5369f9085b77e27d0ce89c985937ec7771a8d)]
-  Untyped filter support ([#637](https://github.com/stumpapp/stump/issues/637)) [[fdcb08f](https://github.com/stumpapp/stump/commit/fdcb08fb2d463383595026fa383cfba941af872f)]
-  Bug fixes for book club [[6438e46](https://github.com/stumpapp/stump/commit/6438e46d618fbcfaf28607ac174dbc4b21f84b1d)]
-  Refactoring book_club mutation to split up files [[73e6091](https://github.com/stumpapp/stump/commit/73e60916e763b462afb179563ddf7735b5e21737)]
-  Refactoring book_club mutation to split up files [[aaf0f43](https://github.com/stumpapp/stump/commit/aaf0f43cd138760df6b0e16c0ea6e628e9b06e13)]
-  Refactoring book_club mutation and adding unit tests [[3963d5f](https://github.com/stumpapp/stump/commit/3963d5f9c522c70f620241684b8c29a4ad6c598a)]
-  Fixing unit tests [[e175b7d](https://github.com/stumpapp/stump/commit/e175b7d9e0190409dc091e2391b8ed8043f16e26)]
-  Unit tests for reading lists [[d2ff453](https://github.com/stumpapp/stump/commit/d2ff4539941ddcc5a3c40d2b687360f18dfb9e3d)]
-  More unit tests for book club [[68f5098](https://github.com/stumpapp/stump/commit/68f50983c8ae9afbe705cb2bf93ccd14385ae8b4)]
-  Adding unit tests for book club entity [[1d97824](https://github.com/stumpapp/stump/commit/1d978242f441e8c52ec3fcf9a7ce323a7a9dba83)]
-  Removing old comment [[449832c](https://github.com/stumpapp/stump/commit/449832c429536079f76017e1e06a1dc8755d8bdd)]
-  Adding book club invitations, members, and schedule to the graphql api [[f157bfe](https://github.com/stumpapp/stump/commit/f157bfecb879a9e86d342fba92f806a18550efdf)]
-  Adding book club current_book graphql object [[c361b13](https://github.com/stumpapp/stump/commit/c361b13e49150d74cf49673eee48709c408fd97b)]
-  Merge branch &#x27;breaking/sea-orm&#x27; of github.com:stumpapp/stump into breaking/sea-orm [[8f1f6d2](https://github.com/stumpapp/stump/commit/8f1f6d266808682ed177490f3109ececb2313a0d)]
-  upload api [[5fc2172](https://github.com/stumpapp/stump/commit/5fc217263fa1dcc11aab6853dd86ad1b54258bf5)]
-  Fix for reading log file info async [[503f33e](https://github.com/stumpapp/stump/commit/503f33e25d1a828ad401ff75c24e0514f1b18d81)]
-  Fix for reading log file info async [[51b5d49](https://github.com/stumpapp/stump/commit/51b5d4939f595c90328fdda295abd71673e5c4bb)]
-  Merge remote-tracking branch &#x27;darby/breaking/sea-orm-changes-log-api&#x27; into breaking/sea-orm [[0bac969](https://github.com/stumpapp/stump/commit/0bac969dc5a8a6e305b63bcec103d8d48b563d88)]
-  Adding log subscription file [[f2dd309](https://github.com/stumpapp/stump/commit/f2dd309ef5b106580eceadb9e37c554f12de8e28)]
-  note [[fcc1b9d](https://github.com/stumpapp/stump/commit/fcc1b9d1a021daa00d7648c87bbfd4086a03b254)]
-  Merge remote-tracking branch &#x27;darby/breaking/sea-orm-changes-log-api&#x27; into breaking/sea-orm [[9f007eb](https://github.com/stumpapp/stump/commit/9f007eb07179e1b3e49aeff2ca9d99e24b0f5256)]
-  Adding tail log api for graphql [[9b07ca8](https://github.com/stumpapp/stump/commit/9b07ca8ebb016872f52f349f12f40e9cdc1c0421)]
-  wip: all over the place, emailer, filesystem, upload [[0f77269](https://github.com/stumpapp/stump/commit/0f7726950528ff2a77a11027800beccce838ee7e)]
-  Adding log deletion [[50407c6](https://github.com/stumpapp/stump/commit/50407c6ff3d5f30b626aa6ec0434d78dd409afe8)]
-  Adding generic pagination functions [[1229dcc](https://github.com/stumpapp/stump/commit/1229dccf2b713b22686d7665edee6e8753ee3fbe)]
-  Removing epub mock tests [[314d9b2](https://github.com/stumpapp/stump/commit/314d9b28c3bd4eb128e9e390e42c11b2674d525b)]
-  Adding unit tests for epub graphql object [[e5dc15d](https://github.com/stumpapp/stump/commit/e5dc15df11402cb4c8e9b8fd1e7d6cceb534f493)]
-  Adding reading_list unit tests [[fc6a306](https://github.com/stumpapp/stump/commit/fc6a3062171c82685bcb3305dc54775339da3d77)]
-  Adding tests for metadata overview [[ba23e35](https://github.com/stumpapp/stump/commit/ba23e35fccf30a1188ee1db354c753f8d89d744f)]
-  Adding unit tests for tag graphql api [[98f2b5d](https://github.com/stumpapp/stump/commit/98f2b5d45c6aac2eaef825d0c3ddd0a86630178d)]
-  rename to MediaMetadataOverview as to not conflate with MediaMetadata singular object [[1087de8](https://github.com/stumpapp/stump/commit/1087de8cbdd715fba4d27374d5b35502d060a18b)]
-  Adding tags graphql api [[214ec19](https://github.com/stumpapp/stump/commit/214ec19953bfae7ac9dbf8eacd37e5e46605691a)]
-  Adding media metadata with no filtering support [[97c300e](https://github.com/stumpapp/stump/commit/97c300e8ba70e90a0ecaf729b44d684552dbd986)]
-  fix non-active model inserts [[a92db83](https://github.com/stumpapp/stump/commit/a92db831861ad138ace28158e858367a98f045ae)]
-  Fixing id column for reading list items [[6024acb](https://github.com/stumpapp/stump/commit/6024acbb3fdcb948642418c5b48770b52d2aab61)]
-  small changes [[8b5c2a0](https://github.com/stumpapp/stump/commit/8b5c2a0abf1f6daf886d4e2beac98f6388c33d09)]
-  Adding epub query and mutation graphql apis [[d7f1b84](https://github.com/stumpapp/stump/commit/d7f1b84b6c36b53ed4a301b66893009b0d0324c7)]
-  wip: book club api [[4c2111f](https://github.com/stumpapp/stump/commit/4c2111fef83fadb3a7e9a4ee168d8f4ea46293ab)]
-  wip: start book club api [[ff8083b](https://github.com/stumpapp/stump/commit/ff8083b899666374f8989831715757f01c921cf6)]
-  add unpaginated pagination variant [[86b99b2](https://github.com/stumpapp/stump/commit/86b99b2b8344a8f06bd476a5d5895ddd918c7a2b)]
-  reorg, push up last nights work [[c7738d9](https://github.com/stumpapp/stump/commit/c7738d9b6b4170654fdce6835b8446e263e21a56)]
-  wip: series api [[e7c544b](https://github.com/stumpapp/stump/commit/e7c544bafcdd93eb3d7a9e60b96937cc65f3918d)]
-  small changes [[750296a](https://github.com/stumpapp/stump/commit/750296a8f7280eaacbd4eb76f5ee570a44a6bb3b)]
-  Adding RBAC conditions for reading list lookups [[df6e4bd](https://github.com/stumpapp/stump/commit/df6e4bd036728c2b54c2a1324fc9cbcadb7f8103)]
-  Adding graphql api for reading lists [[f93364f](https://github.com/stumpapp/stump/commit/f93364f6f2cf0f12d71bf2983b4ded8da040cb2c)]
-  Merge branch &#x27;breaking/sea-orm&#x27; of github.com:stumpapp/stump into breaking/sea-orm [[4aa9daf](https://github.com/stumpapp/stump/commit/4aa9daf7a99cc937f3225541d5c043accce4127c)]
-  round out library api [[5f72532](https://github.com/stumpapp/stump/commit/5f725320c81cbb66cdc474e8ab8d68c63f1f45fc)]
-  document error [[cfdf9fe](https://github.com/stumpapp/stump/commit/cfdf9fe6bbeeba5060cd4f89fe15ed8b801a10c3)]
-  wip: library api, scan history and last scan [[0b4c42d](https://github.com/stumpapp/stump/commit/0b4c42dee5193920c3c4ea4f58175843799e9356)]
-  wip: library api [[a3e0c07](https://github.com/stumpapp/stump/commit/a3e0c07b323733b7ff610a71a37f7c01a4df4d15)]
-  fix clean_library deleting everything lol [[f6c8c01](https://github.com/stumpapp/stump/commit/f6c8c0100433d1aee67d177756a7e3ffa37a1071)]
-  update library [[f62ae67](https://github.com/stumpapp/stump/commit/f62ae677a80c2f0fade614fe05096a4b2516e0a9)]
-  create_library mutation [[d5f0c63](https://github.com/stumpapp/stump/commit/d5f0c63163eaaffb815eaad824eff5d93bc3b68b)]
-  wip: graphql stuff [[c67dff0](https://github.com/stumpapp/stump/commit/c67dff0bdfc2426b06210d5582cbe2e02889ee7d)]
- 🚧 (core, graphql): SeaORM migration focus on filesystem operations ([#633](https://github.com/stumpapp/stump/issues/633)) [[9efbe86](https://github.com/stumpapp/stump/commit/9efbe8614a617f0e73e013b5e4d28118977eedc5)]
-  wip: update library_config.rs [[5d5e248](https://github.com/stumpapp/stump/commit/5d5e2484852b07157c1841ba40eb9a3d5a9a149c)]
-  wip: fix imports [[6b29605](https://github.com/stumpapp/stump/commit/6b29605bec33e7d847a11383f5125b31273c2105)]
-  wip: restructure [[356ffa6](https://github.com/stumpapp/stump/commit/356ffa6a0bebfe5c6d9a4b05b7b7689d7a1412a6)]
-  wip: scanning and filesystem [[6a7e172](https://github.com/stumpapp/stump/commit/6a7e1724a163c15cac5c946ac57fc3c7e801a668)]
-  Fix infinite recursion bug [[edcd3be](https://github.com/stumpapp/stump/commit/edcd3becec8825dd01bcbef24f0787339c742072)]
-  wip: restructure and planning [[2a4de99](https://github.com/stumpapp/stump/commit/2a4de99d2239c91b54ef0a5ce500f4514301e621)]
-  wip: convert filesystem to sea-orm [[f89f8a4](https://github.com/stumpapp/stump/commit/f89f8a44c4af7dacde9cb0b89aadc678eb61c7f0)]
-  fucking around with graphql [[17079e3](https://github.com/stumpapp/stump/commit/17079e34cabcdeb4049c073ec8f3eff1f000a2ba)]
-  notes [[1b32a4b](https://github.com/stumpapp/stump/commit/1b32a4bc4effddf705afbbfed4c520ac62d423f2)]
-  fix stack overflow? [[7e1186a](https://github.com/stumpapp/stump/commit/7e1186a0b6d7e93e7b5d2dd95a26ad29ecae0e78)]
-  Fix for library watchers in sea-orm [[822802a](https://github.com/stumpapp/stump/commit/822802ae12bf6a61ff3227da90a2b899578acfb8)]
-  wip: fixing server compile [[caeba85](https://github.com/stumpapp/stump/commit/caeba852320c00ee5b6fb4c83fca476d04b55eb9)]
-  woohoo! it compiles, added prisma back while building migration path [[870a2ef](https://github.com/stumpapp/stump/commit/870a2efc6058074aa3ab9e8b0f823acede5db22a)]
-  wip: save place, so much to do [[c2935f8](https://github.com/stumpapp/stump/commit/c2935f881e08fcec65b08908e6d07cbe31b0a308)]
-  wip: age restriction filter, library hidden filter [[9480a01](https://github.com/stumpapp/stump/commit/9480a0146be19057fbd38f12fd8bcf95603fd2d9)]
-  wip: series_scan_job and utils [[8ea7cce](https://github.com/stumpapp/stump/commit/8ea7cce194c5b7049f7c20ef50c5ce73d303c73e)]
-  wip: scanner utils [[ae22a0c](https://github.com/stumpapp/stump/commit/ae22a0c9bea36340ab22064a9626503de20857bf)]
-  update context and error [[513c4aa](https://github.com/stumpapp/stump/commit/513c4aac50b179a305e8259571d7c0e48ded677f)]
-  update server config init [[84964be](https://github.com/stumpapp/stump/commit/84964bef2149d6327acf263edcefeb07cf8bdbcc)]
-  BIG wip, define entities, start fixing job crate [[00ea4ea](https://github.com/stumpapp/stump/commit/00ea4ea29b5f8ff9ab15a4ce8cd840b5a287a7a7)]


<a name="0.0.12"></a>
## 0.0.12 (2025-08-24)

### Added

- ✨ Reset scroll on page change and 🐛 fix allow scrolling on sidebar ([#713](https://github.com/stumpapp/stump/issues/713)) [[2b46703](https://github.com/stumpapp/stump/commit/2b467033133440837d9c5f26ca25d3623952d263)]
- ✨ Auto Scaling Option and 🐛 Fix double paged width scaling ([#707](https://github.com/stumpapp/stump/issues/707)) [[2b0b3c7](https://github.com/stumpapp/stump/commit/2b0b3c74f0c4a60e261d673587def0e57602a0da)]
- ✨ Add ctrl + scroll to zoom and left/middle click to pan for paged reader ([#704](https://github.com/stumpapp/stump/issues/704)) [[041b459](https://github.com/stumpapp/stump/commit/041b4595c91238f6ba33d9ff1532e928ea150525)]
- ✨ Add toggle to separate the page that follows the cover ([#702](https://github.com/stumpapp/stump/issues/702)) [[116563b](https://github.com/stumpapp/stump/commit/116563b4e8c441824fde43a0e2b5787b55da2d9e)]

### Changed

- 🔧 Update &#x60;targetSdkVersion&#x60; to 35 for Android ([#708](https://github.com/stumpapp/stump/issues/708)) [[9aaa27a](https://github.com/stumpapp/stump/commit/9aaa27a5ccc596bf12775b3fef24133bc86e645c)]
- ♻️ Refactor &#x60;BookReaderScene&#x60; to use effect-based re-routing [[f3792d5](https://github.com/stumpapp/stump/commit/f3792d594fa8c344c29104fea949190eda45f844)]

### Fixed

- 🐛 Fix: Apply fonts to books and 💄 dropdown boxes render the font ([#721](https://github.com/stumpapp/stump/issues/721)) [[df74101](https://github.com/stumpapp/stump/commit/df74101b3b85b6145e6daa14b08329b8407bc6f1)]
- 🐛 Fix inability to set atkinson hyperlegible font ([#719](https://github.com/stumpapp/stump/issues/719)) [[1d86817](https://github.com/stumpapp/stump/commit/1d8681783619253bef8df872e28cf628a45441bd)]
- 🐛 Fix inability to save after removing ignore rules ([#716](https://github.com/stumpapp/stump/issues/716)) [[fd40288](https://github.com/stumpapp/stump/commit/fd402883d427218b7dd2b4af0b76afff9c5aaa8f)]
- 🐛 Fix flashing between pages ([#715](https://github.com/stumpapp/stump/issues/715)) [[a5f86b2](https://github.com/stumpapp/stump/commit/a5f86b277940f9bff5920892c1dc8cec858dc298)]
- 🐛 Fix click to flip page (SideBarControl) issues ([#706](https://github.com/stumpapp/stump/issues/706)) [[e08bc1a](https://github.com/stumpapp/stump/commit/e08bc1aae561571e352826c21f8fe08fb5fa5504)]
- 🐛 Fix inability to save after toggling &#x27;Generate thumbnail images&#x27; off ([#705](https://github.com/stumpapp/stump/issues/705)) [[e83268c](https://github.com/stumpapp/stump/commit/e83268c2dc3a0ee08f402073d4e7ca67e9ed99d9)]
- 🐛 Fix global &#x60;doublePageBehavior&#x60; setting [[ca3b0b2](https://github.com/stumpapp/stump/commit/ca3b0b20dab9dda9561e9996a3b90140e034a324)]
- 🐛 Fix cover being skipped in vertical reader [[c9ad504](https://github.com/stumpapp/stump/commit/c9ad504b6f91d1cc6f46d6098145cd9406dc652a)]
- 🐛 Prevent duplicate page sets for double-spread reading [[fd12d06](https://github.com/stumpapp/stump/commit/fd12d069bf008bdcba130b4b091d4b9afbe49fad)]
- 🐛 Enforce defaults between preferences store and computed overrides [[a570c93](https://github.com/stumpapp/stump/commit/a570c930afcab46c19a4837cecb09a10244471b3)]
- 🐛 Fix invalid scale for &#x60;ProgressBar&#x60; [[626e858](https://github.com/stumpapp/stump/commit/626e858a3841e237d045847bd25fc6d8d75e5973)]
- 🐛 Fix inability to set global reader flow to anything but paged [[e787b64](https://github.com/stumpapp/stump/commit/e787b6418a9db174dfe45a0071be8a677cd9edbc)]
- 🐛 Fix odd &#x60;react-virtuoso&#x60; render bug [[76b56d4](https://github.com/stumpapp/stump/commit/76b56d4f6b603537b67dc683e3d26480389dec47)]
- 🐛 Fix ltr progress bar when reading rtl [[6299ad7](https://github.com/stumpapp/stump/commit/6299ad78fc0f7a00f1237eddfd78bedb1bc8b807)]
- 🐛 Fix ltr reading experience issues [[354006f](https://github.com/stumpapp/stump/commit/354006f3545389b16744c2ea596ce36915e3d51e)]
- 🐛 Correctly load associated library in &#x60;BookReaderScene&#x60; [[0f7de0a](https://github.com/stumpapp/stump/commit/0f7de0a2bf0a7bfbc2731b51d69d8365227a8070)]
- 🐛 Fix washed out control buttons in &#x60;ReaderHeader&#x60; [[5b7c7c5](https://github.com/stumpapp/stump/commit/5b7c7c503e4b693ad9a46f1c459c64ba36f50f50)]
- 🐛 Fix static progress bar in &#x60;ReaderFooter&#x60; [[97598c9](https://github.com/stumpapp/stump/commit/97598c91cb50c629bd6176c19ad6a8884706db0c)]
- 🐛 Fix broken vertical scroll in &#x60;ImageBasedReader&#x60; [[a2f58b0](https://github.com/stumpapp/stump/commit/a2f58b0445547d2ddac47a166228053c058687f8)]
- 🐛 Fix book-level &#x60;tapSidesToNavigate&#x60; not overriding global ([#681](https://github.com/stumpapp/stump/issues/681)) [[4d636a6](https://github.com/stumpapp/stump/commit/4d636a6837d52f1b941865f78946ae4714be59fe)]

### Miscellaneous

- 🌐 Update translations ([#669](https://github.com/stumpapp/stump/issues/669)) [[0874db0](https://github.com/stumpapp/stump/commit/0874db08934fe7be16db1c5c1154caf9028e17ac)]


<a name="0.0.11"></a>
## 0.0.11 (2025-07-26)

### Added

- ✨ feat(reader): add line-height customization and vertical reading mode per book ([#659](https://github.com/stumpapp/stump/issues/659)) [[40431af](https://github.com/stumpapp/stump/commit/40431af5a6b6dbd47425089f879859fa75c5d009)]
- ✨ (expo,web): Double spread support and unify reader interfaces ([#632](https://github.com/stumpapp/stump/issues/632)) [[da4ee4d](https://github.com/stumpapp/stump/commit/da4ee4d2ce4bd5c13d713aeca999c48e464d101b)]
- ✨ (expo): Image reader global and book-specific settings ([#621](https://github.com/stumpapp/stump/issues/621)) [[a2f0247](https://github.com/stumpapp/stump/commit/a2f024791164c8738866cb4cc684f69de4704ebd)]
- ✨ Add support for library file watcher ([#617](https://github.com/stumpapp/stump/issues/617)) [[c420292](https://github.com/stumpapp/stump/commit/c420292c5fb5c1d3d90570d1f93a395b827b6531)]
- ✨ (expo): Image gallery in controls footer ([#614](https://github.com/stumpapp/stump/issues/614)) [[011a56d](https://github.com/stumpapp/stump/commit/011a56dddf9e8fcb75e2a9ef99f37047b83a70a3)]
- ✨ (expo): Add basic browse stack ([#609](https://github.com/stumpapp/stump/issues/609)) [[5426d37](https://github.com/stumpapp/stump/commit/5426d374187e98f2089f68833bd5a7783dec5935)]
- ✨ Scan matching opf file when scanning metadata for epubs ([#607](https://github.com/stumpapp/stump/issues/607)) [[ecb8acf](https://github.com/stumpapp/stump/commit/ecb8acfa3247fa91a8d14e4d2f24b54ddb13a440)]
- ✨ (expo): Support custom headers and arbitrary OPDS servers ([#604](https://github.com/stumpapp/stump/issues/604)) [[5fdb47e](https://github.com/stumpapp/stump/commit/5fdb47ef355a18bb4d7476281815177b37ecc2af)]
- ✨ Add clickable progress bar for epubs ([#597](https://github.com/stumpapp/stump/issues/597)) [[718f78a](https://github.com/stumpapp/stump/commit/718f78a1a04f5867dde102b7bcfda0c88b7bead9)]
- ✨ (expo): Dynamic app icons, minimal server management, context menus ([#594](https://github.com/stumpapp/stump/issues/594)) [[9a38fea](https://github.com/stumpapp/stump/commit/9a38feac27175625eb1edf3f012cf00b32e654aa)]
- ✨ (expo): Support pinch and zoom while reading ([#591](https://github.com/stumpapp/stump/issues/591)) [[549d7bf](https://github.com/stumpapp/stump/commit/549d7bfc37637f289ea73aa794ff18a32410ef61)]
- ✨ Scan history and basic override configs ([#583](https://github.com/stumpapp/stump/issues/583)) [[c980ed8](https://github.com/stumpapp/stump/commit/c980ed82a11de39624a93c37fc2f02068001310d)]

### Changed

- 📌 Pin &#x60;eslint-config-prettier&#x60; to &#x60;9.1.2&#x60; ([#677](https://github.com/stumpapp/stump/issues/677)) [[ff926b3](https://github.com/stumpapp/stump/commit/ff926b300390da93134d876e31721ae8f6669154)]
- 🔧 Add &#x60;NSAllowsArbitraryLoads&#x60; to info plist ([#672](https://github.com/stumpapp/stump/issues/672)) [[2db6c84](https://github.com/stumpapp/stump/commit/2db6c8483748ff4702a366803567a34bd32af3e6)]
- ⬆️ Bump MSRV ([#631](https://github.com/stumpapp/stump/issues/631)) [[d4d16fb](https://github.com/stumpapp/stump/commit/d4d16fbf59ecba90061461bbfde3b05c80d84157)]
- ♻️ Add chrono feature to utoipa ([#629](https://github.com/stumpapp/stump/issues/629)) [[05a8469](https://github.com/stumpapp/stump/commit/05a846913868d503bb505538362916915471cb8a)]
- ⬆️ Upgrade &#x60;axum&#x60; and related dependencies ([#626](https://github.com/stumpapp/stump/issues/626)) [[a34a745](https://github.com/stumpapp/stump/commit/a34a7458abf2d2f073b568aaa650f16441b513bc)]
- 🍱 Add additional fonts ([#620](https://github.com/stumpapp/stump/issues/620)) [[ce3fd2e](https://github.com/stumpapp/stump/commit/ce3fd2e6fb4d81f1f23742122e90d35be2919ef8)]
- ♻️ Rework book overview to include additional metadata ([#588](https://github.com/stumpapp/stump/issues/588)) [[9bad95c](https://github.com/stumpapp/stump/commit/9bad95c27847783caef46514b43210d4ddbd8ff4)]
- 📌 Pin &#x60;release_binary&#x60; runner to &#x60;ubuntu-22.04&#x60; ([#584](https://github.com/stumpapp/stump/issues/584)) [[8678997](https://github.com/stumpapp/stump/commit/8678997d0b0bbd79b63d80e94cf5defaaade9f3d)]

### Fixed

- 🐛 Fix inaccessible files killing UI for directory picker ([#680](https://github.com/stumpapp/stump/issues/680)) [[8b7ba96](https://github.com/stumpapp/stump/commit/8b7ba96f33d8c011fec9b795e474e1c62567e469)]
- 💚 Fix invalid debian tag ([#673](https://github.com/stumpapp/stump/issues/673)) [[8008ddd](https://github.com/stumpapp/stump/commit/8008dddc061ec30c2fdc066b35716260fad229c5)]
- 🐛 Fix broken tags filter for smart filters ([#662](https://github.com/stumpapp/stump/issues/662)) [[9de5cf8](https://github.com/stumpapp/stump/commit/9de5cf807cd523aae1407d232781153fdb716cdc)]
- 🐛 Remove text &quot;xx pages left&quot; from completed books ([#654](https://github.com/stumpapp/stump/issues/654)) [[69a3308](https://github.com/stumpapp/stump/commit/69a3308eb1c3fd4f876231a8a9e2b4f72144cb63)]
- 🐛 Fix reading progress resetting due to cached data again ([#647](https://github.com/stumpapp/stump/issues/647)) [[72db41c](https://github.com/stumpapp/stump/commit/72db41c2731fbc0ed7c7963795773acc5d7c6d3f)]
- 🐛 Fix addgroup error for numbers beyond busybox limit ([#652](https://github.com/stumpapp/stump/issues/652)) [[12cc0a5](https://github.com/stumpapp/stump/commit/12cc0a51247da9496b17d29c9438f048aeceb3d0)]
- 🐛 Fix metadata detection in RAR processor ([#643](https://github.com/stumpapp/stump/issues/643)) [[d8a8f9c](https://github.com/stumpapp/stump/commit/d8a8f9cc5610076a6491e79f1e09703d0d11b816)]
- 🐛 Actually scan opf when getting metadata ([#625](https://github.com/stumpapp/stump/issues/625)) [[57f03cb](https://github.com/stumpapp/stump/commit/57f03cb4893af0e65b8a51ce40776c635b7db64b)]
- 🐛 Fix incorrect thumbnail names ([#622](https://github.com/stumpapp/stump/issues/622)) [[c6966d4](https://github.com/stumpapp/stump/commit/c6966d4fbaa06f0c160ac90ff10fa144bba84aa7)]
- 🐛 Fix stale progress after exiting epub reader ([#615](https://github.com/stumpapp/stump/issues/615)) [[3e5e1d5](https://github.com/stumpapp/stump/commit/3e5e1d522b8eea1270fccad088c220d0e94680aa)]
- 🐛 Fix epub reader footer page count on mobile ([#608](https://github.com/stumpapp/stump/issues/608)) [[ffe2515](https://github.com/stumpapp/stump/commit/ffe251554e00f57365d93b8fdd8b5038173a4d7f)]
- 🐛 Fix scanning epub without cover ([#605](https://github.com/stumpapp/stump/issues/605)) [[91af565](https://github.com/stumpapp/stump/commit/91af565a7ade837e02e27d360d374390ad325685)]
- 🐛 Fix fallback checks when looking for cover image ([#601](https://github.com/stumpapp/stump/issues/601)) [[5869ac0](https://github.com/stumpapp/stump/commit/5869ac027540e5f9e31fac99a137358f26d391ca)]
- 🐛 Allow sorting media by the last time the file was modified ([#600](https://github.com/stumpapp/stump/issues/600)) [[6c012dd](https://github.com/stumpapp/stump/commit/6c012dde3111a10dec41527a50ca751c079f58d2)]
- 🐛 Fix combobox issue with malformed user-defined URL filters ([#598](https://github.com/stumpapp/stump/issues/598)) [[27965f3](https://github.com/stumpapp/stump/commit/27965f3e4db6c8d75a4cd176b0fcec9293ede0eb)]
- 🐛 Fix directory listing performance issues ([#595](https://github.com/stumpapp/stump/issues/595)) [[699a281](https://github.com/stumpapp/stump/commit/699a281eef07befede5a24e6b17e48797c43c0d1)]
- 💚 Fix &#x60;libpdfium.so&#x60; download for &#x60;arm64&#x60; ([#592](https://github.com/stumpapp/stump/issues/592)) [[d800a3b](https://github.com/stumpapp/stump/commit/d800a3bc871c6e773b90708769c15b6c2074434d)]
- 🐛 (api) Fix metadata api lookup ([#585](https://github.com/stumpapp/stump/issues/585)) [[5769f82](https://github.com/stumpapp/stump/commit/5769f82fc843bd5b7c283c0e0f4e8fba68364bb2)]
- 🐛 (api) Fix path normalization for epub resource lookup ([#582](https://github.com/stumpapp/stump/issues/582)) [[fa3c0e4](https://github.com/stumpapp/stump/commit/fa3c0e41012c598186cbbd2bea1aeba83f1514f2)]

### Miscellaneous

- 🌐 Update translations ([#638](https://github.com/stumpapp/stump/issues/638)) [[69b10bb](https://github.com/stumpapp/stump/commit/69b10bb174828cd061facde075ca51caaf780625)]
- 🔀 Promote experimental changes [[67fc511](https://github.com/stumpapp/stump/commit/67fc5118d92a86cda4f7dac9ed16fb04386bcf67)]
-  Merge branch &#x27;develop&#x27; into experimental [[6a129b1](https://github.com/stumpapp/stump/commit/6a129b1c33d843bc99d3bc15924074f646a8228b)]
-  Merge branch &#x27;develop&#x27; into experimental [[38f8813](https://github.com/stumpapp/stump/commit/38f8813e423fc2154b073838fb4898efb09b2137)]
- 🌐 Update translations (Chinese) ([#644](https://github.com/stumpapp/stump/issues/644)) [[fc34eda](https://github.com/stumpapp/stump/commit/fc34eda03c1ddeef5d057ee7b124f910ab8f94f5)]
- 📝 Update docs to reflect OPF scanning for EPUBs ([#636](https://github.com/stumpapp/stump/issues/636)) [[2890de3](https://github.com/stumpapp/stump/commit/2890de303f2b063e995ff7c809f02a5362dc2753)]
- 🩹 Fix request method for updating job scheduler ([#630](https://github.com/stumpapp/stump/issues/630)) [[10e1f4e](https://github.com/stumpapp/stump/commit/10e1f4e051fb5ba2c547c11d1befeef513230315)]
- 🌐 (multi-language): Update translations ([#623](https://github.com/stumpapp/stump/issues/623)) [[40f0e2c](https://github.com/stumpapp/stump/commit/40f0e2cc7cdac74a27a10275a32b31c46845e9d4)]
- 🔨 Add android dev shell to nix flake ([#628](https://github.com/stumpapp/stump/issues/628)) [[bdb7e7b](https://github.com/stumpapp/stump/commit/bdb7e7bd5c21f36513458bfa6467b36b8c52159f)]
- 🩹 (expo): Fix HTTP requests for older Android versions ([#624](https://github.com/stumpapp/stump/issues/624)) [[905695c](https://github.com/stumpapp/stump/commit/905695c1ca15945d3ffccaea2d3d4bb902fda894)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[73d0346](https://github.com/stumpapp/stump/commit/73d03465119c9c6427a739e429f5cdd98e058b1b)]
- 🌐 (multi-language): Update translations ([#618](https://github.com/stumpapp/stump/issues/618)) [[f17e245](https://github.com/stumpapp/stump/commit/f17e24536c424025c9f3bbcd393e5d32bb337cae)]
- 📝 Correct misleading koreader docs [[1e9e627](https://github.com/stumpapp/stump/commit/1e9e627afe9a46c9dd1c3ef502db051cf99701e0)]
-  Merge pull request [#612](https://github.com/stumpapp/stump/issues/612) from stumpapp/experimental [[31cbda6](https://github.com/stumpapp/stump/commit/31cbda62577c679fc0d1332003411b8db9cb0f3e)]
- 🚧 (expo): Filesystem and downloads management ([#616](https://github.com/stumpapp/stump/issues/616)) [[a296875](https://github.com/stumpapp/stump/commit/a2968754f2cfe9ad4d944198747574ec0e2b4a4d)]
-  Merge branch &#x27;develop&#x27; into experimental [[d6c3eed](https://github.com/stumpapp/stump/commit/d6c3eed9abb3ed8d0c4fb6e18a9ef29e37a73207)]
- 🩹 Switch to ProcessorError and asyncify thumbnail removal ([#613](https://github.com/stumpapp/stump/issues/613)) [[74f395c](https://github.com/stumpapp/stump/commit/74f395ccb4456b6bcc526ec870e94826ed427195)]
- 🌐 (multi-language): Update translations ([#602](https://github.com/stumpapp/stump/issues/602)) [[06e6d84](https://github.com/stumpapp/stump/commit/06e6d84c7c2106d8096c239dbf6eaaea66a3f30c)]
- 🩹 Fix missing error logs for book failures ([#611](https://github.com/stumpapp/stump/issues/611)) [[811378f](https://github.com/stumpapp/stump/commit/811378f0145110345a64e158c5f30ec0f85e83d2)]
- 🩹 Improve web manifest PWA file ([#610](https://github.com/stumpapp/stump/issues/610)) [[f9440a8](https://github.com/stumpapp/stump/commit/f9440a8bda73798be8e7c6ef31abed8fcf2aa040)]
- 📄 Add mobile app license [[6154a46](https://github.com/stumpapp/stump/commit/6154a46b54175eb0aab3e616ef8f418a11a0817b)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[45b491c](https://github.com/stumpapp/stump/commit/45b491c7743d332ab7c23f181af98a35664814e8)]
- 🌐 (multi-language): Update translations ([#590](https://github.com/stumpapp/stump/issues/590)) [[326325e](https://github.com/stumpapp/stump/commit/326325eb325318385f2bbd4857865fce4b0c1d7b)]
- 🌐 Update translations (multi) ([#581](https://github.com/stumpapp/stump/issues/581)) [[329eff2](https://github.com/stumpapp/stump/commit/329eff2b3b73c924ab3a81843d108bce83c8fd3d)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[cf17ff6](https://github.com/stumpapp/stump/commit/cf17ff672fc0fcb93401f4afebd3130e45f7c23d)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[299b3aa](https://github.com/stumpapp/stump/commit/299b3aa70369cf661fc2a3db08c132392780bd25)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[9929525](https://github.com/stumpapp/stump/commit/9929525e6edec2aedbbcb8b58326d82c4074cf8f)]
- 🚧 Rewrite RN app to use expo router and build out PoC ([#571](https://github.com/stumpapp/stump/issues/571)) [[8d5d55b](https://github.com/stumpapp/stump/commit/8d5d55b88bfb1d5132d052bdedfdc1e8fdd8fe5d)]


<a name="0.0.10"></a>
## 0.0.10 (2025-02-01)

### Added

- ✨ Make bundled web app a PWA ([#570](https://github.com/stumpapp/stump/issues/570)) [[c957fd3](https://github.com/stumpapp/stump/commit/c957fd3e505072f15b4b965ab6e87fd2e0bfddeb)]
- ✨ Support &#x60;apple-mobile-web-app-capable&#x60; meta ([#567](https://github.com/stumpapp/stump/issues/567)) [[005ba0e](https://github.com/stumpapp/stump/commit/005ba0ea084efb27f912b6b2b1e6f7853c93ecd4)]
- ✨ Support basic series keyword search for OPDS v1.2 ([#558](https://github.com/stumpapp/stump/issues/558)) [[f32244d](https://github.com/stumpapp/stump/commit/f32244de286f8dca5128df7d00b84143157346d3)]
- ✨ Allow disabling job overlay ([#542](https://github.com/stumpapp/stump/issues/542)) [[821c1bc](https://github.com/stumpapp/stump/commit/821c1bc719803a9197f87ee45a82c68d4ac53b46)]
- ✨ Add GET and PUT endpoints for media metadata ([#528](https://github.com/stumpapp/stump/issues/528)) [[6dda732](https://github.com/stumpapp/stump/commit/6dda7326e1dc50cc872fba4c955aff592f7bbbfb)]
- ✨ render children of an epub content item [[2786af4](https://github.com/stumpapp/stump/commit/2786af4ef827a3e363c2e297fbb42bf9d35d1d63)]

### Changed

- 💄 Improve small topbar nav issues ([#540](https://github.com/stumpapp/stump/issues/540)) [[acd8a24](https://github.com/stumpapp/stump/commit/acd8a24043bfd39bb71a493989469539f72bff04)]
- ♻️ Create Preformatted component to render JSON ([#505](https://github.com/stumpapp/stump/issues/505)) [[d744f66](https://github.com/stumpapp/stump/commit/d744f66ef9a26ee29ea1eafcc20b18be81962875)]

### Fixed

- 🐛 Fix update failure for new metadata on existing books ([#577](https://github.com/stumpapp/stump/issues/577)) [[a9cc077](https://github.com/stumpapp/stump/commit/a9cc077b2deb649c02fad04860d37c37d76804c4)]
- 🐛 Fix path error in koreader router ([#576](https://github.com/stumpapp/stump/issues/576)) [[13ac312](https://github.com/stumpapp/stump/commit/13ac312464e54bb8573fb8e0b2ca0cbf97f76d3a)]
- 🐛 Fix incorrect URLs for library thumbnail ops ([#575](https://github.com/stumpapp/stump/issues/575)) [[bcdef1f](https://github.com/stumpapp/stump/commit/bcdef1fbeec855adb4fb3ece6be96c8291930e80)]
- 🐛 Fix logical error preventing force rebuild scans ([#574](https://github.com/stumpapp/stump/issues/574)) [[28cff9d](https://github.com/stumpapp/stump/commit/28cff9d8c2d18167b090c073a98000d75ddec518)]
- 🐛 Remove auto-pagination for &#x60;usePageQuery&#x60; wrapper ([#564](https://github.com/stumpapp/stump/issues/564)) [[2a89107](https://github.com/stumpapp/stump/commit/2a89107f32d83b97076cc96b8023177e4f5e0748)]
- 🐛 Fix &#x60;TemplateRegistrationFailed&#x60; error when sending email ([#550](https://github.com/stumpapp/stump/issues/550)) [[25d0deb](https://github.com/stumpapp/stump/commit/25d0deb2989a8ad1edd7b22da639f01a1c448a8c)]
- 🐛 Enforce case-insensitive username uniqueness  ([#557](https://github.com/stumpapp/stump/issues/557)) [[1331426](https://github.com/stumpapp/stump/commit/1331426f759e40274c26f85cfaea7851be0dd944)]
- 🐛 Fix unordered OPDS entries ([#553](https://github.com/stumpapp/stump/issues/553)) [[63dc413](https://github.com/stumpapp/stump/commit/63dc413917420b68c5fe92221d2d2cd4fa5243b6)]
- ✏️ Fix missing whitespace in upload modal ([#547](https://github.com/stumpapp/stump/issues/547)) [[10eaee0](https://github.com/stumpapp/stump/commit/10eaee0e2e526aba4be2009fe55d03979f2b86ae)]
- 🐛 Restore media/series when previously missing ([#529](https://github.com/stumpapp/stump/issues/529)) [[21cced8](https://github.com/stumpapp/stump/commit/21cced8d64be95560ca82654aaff1fd1bf1f49d7)]
- 🐛 Fix invalid method for cancel job ([#527](https://github.com/stumpapp/stump/issues/527)) [[0ebe1ad](https://github.com/stumpapp/stump/commit/0ebe1ada1036fa72780e8593b56d4d923822e45e)]
- 🐛 fix bookmark click redirect ([#525](https://github.com/stumpapp/stump/issues/525)) [[638fafd](https://github.com/stumpapp/stump/commit/638fafd7fae0ec1f7b8202856e41a653013c7403)]

### Miscellaneous

- 🌐 Update translations (Japanese) ([#578](https://github.com/stumpapp/stump/issues/578)) [[899084d](https://github.com/stumpapp/stump/commit/899084d654d653a3af5017fe2ecf24f317e7d1a9)]
- 🔨 Fix flake.nix so its usable ([#579](https://github.com/stumpapp/stump/issues/579)) [[d1d264f](https://github.com/stumpapp/stump/commit/d1d264f5dcd5bda006ed93f47f999912f13bf714)]
- 🌐 Update translations (multi) ([#572](https://github.com/stumpapp/stump/issues/572)) [[370e39b](https://github.com/stumpapp/stump/commit/370e39b73d34c2bb21b0359b51acdf84f0a62a50)]
- 🌐 Update translations (multi) ([#562](https://github.com/stumpapp/stump/issues/562)) [[5828147](https://github.com/stumpapp/stump/commit/5828147bfccfaa378d16d08ed18250609c0e834d)]
- 🔀 Promote experimental features ([#560](https://github.com/stumpapp/stump/issues/560)) [[6676d34](https://github.com/stumpapp/stump/commit/6676d3452c2654515261f907c86bf9a2f2f934bd)]
-  Merge branch &#x27;develop&#x27; into experimental [[e7cde28](https://github.com/stumpapp/stump/commit/e7cde2839f7ffc36d742c3633b02310ff352d966)]
- 📝 Remove Tachiyomi plans from repo and docs ([#554](https://github.com/stumpapp/stump/issues/554)) [[2cf45b4](https://github.com/stumpapp/stump/commit/2cf45b41ad179f1b48d8563524436e3999a3707d)]
- 🌐 Update translations (multi) ([#543](https://github.com/stumpapp/stump/issues/543)) [[4f5c470](https://github.com/stumpapp/stump/commit/4f5c470fe6750bf9d86a9dda3cf1de25c5c58ca5)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[6d7759d](https://github.com/stumpapp/stump/commit/6d7759dc0b762acc706d90fd170a54f99d6e9785)]
- 🌐 Update translations (Japanese) ([#535](https://github.com/stumpapp/stump/issues/535)) [[d34f10d](https://github.com/stumpapp/stump/commit/d34f10dc249d53f69f4bd9e679c4fa074f36a4b0)]
-  Change CORS layer construction to allow wildcard ([#538](https://github.com/stumpapp/stump/issues/538)) [[9459fb7](https://github.com/stumpapp/stump/commit/9459fb78a528116d318dca92adf040776f52fcd5)]
- 🌐 Update translations ([#489](https://github.com/stumpapp/stump/issues/489)) [[2dc4fef](https://github.com/stumpapp/stump/commit/2dc4fefdf218cb8043397138cc4ce90caed9711a)]
-  Merge remote-tracking branch &#x27;origin/experimental&#x27; into experimental [[89e1885](https://github.com/stumpapp/stump/commit/89e18859a04288cd7c386dcad22859191bd73661)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[b56f999](https://github.com/stumpapp/stump/commit/b56f999a836d1133143a801fa234d34b4365b113)]
-  Merge pull request [#521](https://github.com/stumpapp/stump/issues/521) from xendke/recursive-epub-toc [[ab52b2a](https://github.com/stumpapp/stump/commit/ab52b2a5a8350a58e134ff8089f53a40d5d375a5)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[312f5b3](https://github.com/stumpapp/stump/commit/312f5b306d9e3b2d03fb045d0776d9d7237101fa)]


<a name="0.0.9"></a>
## 0.0.9 (2024-12-08)

### Fixed

- 🐛 Fix API key OPDS links in v1.2 feed ([#518](https://github.com/stumpapp/stump/issues/518)) [[6984bfe](https://github.com/stumpapp/stump/commit/6984bfecac3c408c4294e1f19ec7c47d3b081d1d)]
- 🐛 Fix Path extractor error in v1.2 OPDS router [[b06ee48](https://github.com/stumpapp/stump/commit/b06ee4896e86de22c3073dc6ee38bab2abc22ee5)]


<a name="0.0.8"></a>
## 0.0.8 (2024-12-04)

### Added

- ✨ KoReader sync and API keys ([#490](https://github.com/stumpapp/stump/issues/490)) [[4055495](https://github.com/stumpapp/stump/commit/4055495caf7ce3fcedca14a484fdc73aa32531c0)]
- ✨ Add support for uploading books ([#492](https://github.com/stumpapp/stump/issues/492)) [[d4bf121](https://github.com/stumpapp/stump/commit/d4bf1218b5a10359470a56e1ab0a4455ac26f06f)]
- ✨ Extend smartlist filters for series metadata ([#475](https://github.com/stumpapp/stump/issues/475)) [[5a16c99](https://github.com/stumpapp/stump/commit/5a16c9907cf6d1b49a0822e96043ea750d9be508)]
- ✨ Smart list filter builder ([#464](https://github.com/stumpapp/stump/issues/464)) [[5906397](https://github.com/stumpapp/stump/commit/5906397a44f7569a363d22d652fbe03d71be3a0b)]

### Changed

- 💄 Add splash animation within web index file ([#503](https://github.com/stumpapp/stump/issues/503)) [[5935ed4](https://github.com/stumpapp/stump/commit/5935ed4f37301426ffa6b1ab55e8904344daa48e)]
- 🎨 Misc server housekeeping ([#499](https://github.com/stumpapp/stump/issues/499)) [[c7b6e9c](https://github.com/stumpapp/stump/commit/c7b6e9cbf2149212072ea6cc12c20f379c3139fd)]
- ⬆️ Update &#x60;arrayvec&#x60; transient dependency ([#494](https://github.com/stumpapp/stump/issues/494)) [[397a000](https://github.com/stumpapp/stump/commit/397a0003296db226f3e8e343722b6493237e9b50)]
- ⬆️ Upgrade frontend-tooling and docs ([#486](https://github.com/stumpapp/stump/issues/486)) [[95e7da2](https://github.com/stumpapp/stump/commit/95e7da27364283d05382f3652df891ca6196398e)]
- 🍱 Add SVG logo to repo ([#479](https://github.com/stumpapp/stump/issues/479)) [[756f9a6](https://github.com/stumpapp/stump/commit/756f9a6a78b16052ae67a808392d81afd1137399)]
- ♻️ Refactor media API into multiple modules ([#477](https://github.com/stumpapp/stump/issues/477)) [[0f34c96](https://github.com/stumpapp/stump/commit/0f34c967ebea7cd20f6f69e6a21747f61b0a3b52)]
- 🚚 Move generated types to &#x60;sdk&#x60; package ([#471](https://github.com/stumpapp/stump/issues/471)) [[cdbcbfd](https://github.com/stumpapp/stump/commit/cdbcbfd0c7def6dbb2e1b31f73a644828fe24dca)]
- ♻️ Add macro for generating smart filters ([#465](https://github.com/stumpapp/stump/issues/465)) [[97859f8](https://github.com/stumpapp/stump/commit/97859f813f81793088e52ea16955af7e75f2b0e4)]
- ♻️ Rewrite &#x60;api&#x60; package as standalone &#x60;sdk&#x60; ([#457](https://github.com/stumpapp/stump/issues/457)) [[ad84b66](https://github.com/stumpapp/stump/commit/ad84b66ccdf88dc9a29eb7a8722c0bfb81ab5727)]

### Fixed

- 🐛 Fix docs build and add CI check ([#508](https://github.com/stumpapp/stump/issues/508)) [[43f8e2b](https://github.com/stumpapp/stump/commit/43f8e2bf2181032170509520f1393637f3ba2a12)]
- 🐛 Update &#x60;koreader_hash&#x60; during visit [[f89525d](https://github.com/stumpapp/stump/commit/f89525d926ecac95d8b9db656b0b01eddfce502a)]
- 🐛 Fix 415 error for scan library request [[564e2cb](https://github.com/stumpapp/stump/commit/564e2cb211871ac7fc5e92ac3a190c1da416145b)]
- 🐛 Fix incorrect method for scan handler [[c4645b4](https://github.com/stumpapp/stump/commit/c4645b44e1b73fe63d1ca019395541882f6e7e86)]
- 🐛 Fix popover and dropdown on mobile sidebar ([#501](https://github.com/stumpapp/stump/issues/501)) [[9bd3625](https://github.com/stumpapp/stump/commit/9bd36255f7dc0fce89f395e6615d2838ea89adc1)]
- 🐛 Fix unresponsive app after closing modal within dropdown ([#497](https://github.com/stumpapp/stump/issues/497)) [[f238317](https://github.com/stumpapp/stump/commit/f238317a363214f33d39d15d7ac5599d2704e536)]
- ✏️ Run cspell to correct spelling errors ([#496](https://github.com/stumpapp/stump/issues/496)) [[522dd50](https://github.com/stumpapp/stump/commit/522dd5025a34815015286d265971601a963c6727)]
- 🐛 Fix request method for clean library [[ffc7364](https://github.com/stumpapp/stump/commit/ffc7364e5e032d319dd12a111eaa75133c5b14bc)]
- 🐛 Fix request method for clean library [[6025514](https://github.com/stumpapp/stump/commit/602551420512ac8023722dff351ab70899740de8)]
- 🐛 Fix root-level books in collection libraries ([#493](https://github.com/stumpapp/stump/issues/493)) [[99703d2](https://github.com/stumpapp/stump/commit/99703d2445862f46a3772b35825280a2f28fc2c8)]
- 🐛 Exclude cover image from double spread and fix rtl ([#491](https://github.com/stumpapp/stump/issues/491)) [[a3a8c85](https://github.com/stumpapp/stump/commit/a3a8c85a6e427b9c441d4f0f801e285b8b1d0d6d)]
- 🐛 Fix cursor-based media queries ([#487](https://github.com/stumpapp/stump/issues/487)) [[87471d7](https://github.com/stumpapp/stump/commit/87471d7c06941d473ecb583365919165b12ad823)]
- 🐛 Fix auth redirect issue after logout ([#485](https://github.com/stumpapp/stump/issues/485)) [[90805f9](https://github.com/stumpapp/stump/commit/90805f9dd04e4d3c6df795a863e177354e29997c)]
- 🐛 Fix bug in FileExplorer that broke clicking on books ([#481](https://github.com/stumpapp/stump/issues/481)) [[4187ec3](https://github.com/stumpapp/stump/commit/4187ec394b154f108f1435a434c397852ea74926)]
- 🐛 Smartlist and misc SDK-related fixes ([#474](https://github.com/stumpapp/stump/issues/474)) [[75c1068](https://github.com/stumpapp/stump/commit/75c1068c4e9d2d85ae865104b63b73ddd40085be)]

### Miscellaneous

- 🔀 Promote experimental features to nightly ([#504](https://github.com/stumpapp/stump/issues/504)) [[304f6a2](https://github.com/stumpapp/stump/commit/304f6a245c8392e95554f0a5667821cb709f1a0a)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[c7e0d30](https://github.com/stumpapp/stump/commit/c7e0d303b874f117187fa4e7f99339630d779a8d)]
- 📝 Document upload functionality ([#498](https://github.com/stumpapp/stump/issues/498)) [[52af5fb](https://github.com/stumpapp/stump/commit/52af5fbfddf44f4d4568c8afbc48b792be68311f)]
- 🌐 Update translations ([#470](https://github.com/stumpapp/stump/issues/470)) [[f564873](https://github.com/stumpapp/stump/commit/f564873f5e0d1875511eaf1615080341bb551a0a)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[cf12bfd](https://github.com/stumpapp/stump/commit/cf12bfdfc6dc1347039c4bb35d085b4e4852ee56)]
-  Wrap large enum variants in &#x60;Box&#x60; ([#484](https://github.com/stumpapp/stump/issues/484)) [[5608b5b](https://github.com/stumpapp/stump/commit/5608b5bc4dbe6f2f473b7b357d3766f527e40433)]
- 🖥️ Desktop-related cleanup and fixes ([#483](https://github.com/stumpapp/stump/issues/483)) [[75f97cc](https://github.com/stumpapp/stump/commit/75f97cc9fa94ed73b5c649cd79f389a17d3dfcec)]
- 🖥️ Tauri V2 migration and native credential store ([#480](https://github.com/stumpapp/stump/issues/480)) [[6197d1d](https://github.com/stumpapp/stump/commit/6197d1d779cf62c6077af67f3419e6c4a8d05db2)]
-  Merge pull request [#476](https://github.com/stumpapp/stump/issues/476) from stumpapp/experimental [[9d35ba9](https://github.com/stumpapp/stump/commit/9d35ba9f1c6207153e24c658090a6cbcdfae7e0a)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[1680fd2](https://github.com/stumpapp/stump/commit/1680fd27727e8721ce6a41b63daa8518cd96acc0)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[fe5a043](https://github.com/stumpapp/stump/commit/fe5a0433ecf2b0d6ad347c47fe5256240790158e)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[5095fa8](https://github.com/stumpapp/stump/commit/5095fa88d727c9ec38c4a75b70c122181aaec04e)]
- 🚧 Restructure book clubs ([#461](https://github.com/stumpapp/stump/issues/461)) [[af9ea58](https://github.com/stumpapp/stump/commit/af9ea58cc45203399ab212320459181bbbd759c5)]


<a name="0.0.7"></a>
## 0.0.7 (2024-10-10)

### Added

- ✨ Add image reader experience options ([#453](https://github.com/stumpapp/stump/issues/453)) [[185badd](https://github.com/stumpapp/stump/commit/185badd56844d0c3487820b880d419715c1e214f)]
- ✨ Support full windows path navigation ([#431](https://github.com/stumpapp/stump/issues/431)) [[ee78d6b](https://github.com/stumpapp/stump/commit/ee78d6bc63a851dc45b51ad90c9be9602b15ef60)]
- ✨ Scanner ignore rules and 💄 library settings refactor ([#422](https://github.com/stumpapp/stump/issues/422)) [[3ab0593](https://github.com/stumpapp/stump/commit/3ab05934e3d8fe54af09cf9893756f2aa81a7103)]
- ✨ OPDS V2 Support ([#367](https://github.com/stumpapp/stump/issues/367)) [[c5f1506](https://github.com/stumpapp/stump/commit/c5f1506dd923344f0b89535a6a9ac59875cbd69b)]

### Changed

- 🚨 Run clippy pedantic ([#469](https://github.com/stumpapp/stump/issues/469)) [[d25de2d](https://github.com/stumpapp/stump/commit/d25de2d771c2af773817561e1014cc32c0e445d1)]
- 🚨 Fix fmt after rust upgrade ([#463](https://github.com/stumpapp/stump/issues/463)) [[562b02c](https://github.com/stumpapp/stump/commit/562b02c0663bd1db2cd38c48df209a5c638cadc7)]
- ⬆️ Update rust to &#x60;1.81.0&#x60; ([#458](https://github.com/stumpapp/stump/issues/458)) [[dd4966e](https://github.com/stumpapp/stump/commit/dd4966e03b08350a1ce1676e7c1d907b1a84049f)]
- ♻️ Refactor upload image and add max_size ([#449](https://github.com/stumpapp/stump/issues/449)) [[488f37e](https://github.com/stumpapp/stump/commit/488f37ee65f89cf96766d714da9b889cf426b1a3)]
- 💄 Add custom user-submitted themes ([#444](https://github.com/stumpapp/stump/issues/444)) [[3cc39f0](https://github.com/stumpapp/stump/commit/3cc39f0d90ffb354cfb9fb064c0b851b8004c4d0)]
- ⚡ Refactor thumbnail generation and scanner IO operations ([#426](https://github.com/stumpapp/stump/issues/426)) ([#442](https://github.com/stumpapp/stump/issues/442)) [[a05cab6](https://github.com/stumpapp/stump/commit/a05cab6bdc4a5d57bb45361b84adcf537230a1a0)]
- ⬆️ Update bundled &#x60;PDFium&#x60; version in Docker ([#443](https://github.com/stumpapp/stump/issues/443)) [[383f517](https://github.com/stumpapp/stump/commit/383f5170e361afbb90a3cdf5fa282f0fe713f049)]
- 💄 Library redesign follow-up and fixes ([#428](https://github.com/stumpapp/stump/issues/428)) [[f1f4529](https://github.com/stumpapp/stump/commit/f1f4529e020530b607b80332facb8344a6796c96)]
- ♻️ Update &#x60;axum&#x60; and refactor middlewares ([#400](https://github.com/stumpapp/stump/issues/400)) [[f643885](https://github.com/stumpapp/stump/commit/f643885667a36581065c40daa624374279260108)]

### Fixed

- 🐛 Fix transparent nav for library tabs ([#468](https://github.com/stumpapp/stump/issues/468)) [[a51ba78](https://github.com/stumpapp/stump/commit/a51ba78c87ce64179238ec71dcfdada325b2cacd)]
- 💚 Fix latest builds for rootless docker ([#455](https://github.com/stumpapp/stump/issues/455)) [[630b2c3](https://github.com/stumpapp/stump/commit/630b2c3c8b91ba5f96a5469e198fb534f0624f13)]
- 🐛 Fix PDF books in OPDS V2 catalog ([#454](https://github.com/stumpapp/stump/issues/454)) [[72d7263](https://github.com/stumpapp/stump/commit/72d7263f16343f260bcf58ace9971d9d807047e4)]
- 🐛 Fix create/edit user form submit ([#452](https://github.com/stumpapp/stump/issues/452)) [[6948cb6](https://github.com/stumpapp/stump/commit/6948cb601570c6ba5e806e7659f372e35517024d)]
- 🐛 Fix Cantook crash on Android ([#448](https://github.com/stumpapp/stump/issues/448)) [[d4f07b7](https://github.com/stumpapp/stump/commit/d4f07b7ce5bbf1dea97039e2ba4e46314c5fbde5)]
- 💚 Fix &#x60;archs&#x60; input for experimental docker build [[74e867a](https://github.com/stumpapp/stump/commit/74e867aae1915f81fa499cd7b8ccfe7763383bf6)]

### Miscellaneous

- 💸 Add opencollective to funding.yml [[3d71924](https://github.com/stumpapp/stump/commit/3d719248670893c24a9e765475318e5eaa4b6d0e)]
- 🌐 Update translations ([#467](https://github.com/stumpapp/stump/issues/467)) [[ba36020](https://github.com/stumpapp/stump/commit/ba36020543f6e7f44f305c84737c6aebd4f6c4b6)]
- 📝 Add OPDS testing reviews for Foliate, Thorium, Cantook and Librera ([#466](https://github.com/stumpapp/stump/issues/466)) [[f397c8b](https://github.com/stumpapp/stump/commit/f397c8b2358677314375cb906e0338b0fd44dead)]
- 🌐 Update translations ([#462](https://github.com/stumpapp/stump/issues/462)) [[c6506de](https://github.com/stumpapp/stump/commit/c6506deb6afc45384508ebb4af609dd23dae5bf9)]
- 🌐 Update translations ([#456](https://github.com/stumpapp/stump/issues/456)) [[4095d1b](https://github.com/stumpapp/stump/commit/4095d1bc60670a1cbbb83b7a6e3e09766e3b5738)]
- 🌐 Update translations ([#446](https://github.com/stumpapp/stump/issues/446)) [[7ab3adb](https://github.com/stumpapp/stump/commit/7ab3adb3cd597ece326ba9a7b3eed82e19c015e9)]
- 🌐 Update translations ([#445](https://github.com/stumpapp/stump/issues/445)) [[07b2e79](https://github.com/stumpapp/stump/commit/07b2e79a52673f38a041311d3d87a0b822186715)]
- 🖥️ Desktop app server management ([#441](https://github.com/stumpapp/stump/issues/441)) [[83d5032](https://github.com/stumpapp/stump/commit/83d50324e1d42030c5ba92a3d7c49ea5791679e4)]
- 🌐 Update translations ([#439](https://github.com/stumpapp/stump/issues/439)) [[f102acf](https://github.com/stumpapp/stump/commit/f102acfb0975262286930699092fc249adbd5701)]
-  Merge pull request [#438](https://github.com/stumpapp/stump/issues/438) from stumpapp/experimental [[7892459](https://github.com/stumpapp/stump/commit/789245982dd4d58c07b28526cecb7a4c6524ec67)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[d60113c](https://github.com/stumpapp/stump/commit/d60113c3439ef8a4edbfa8aa292ede6f33c1ef81)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[daad188](https://github.com/stumpapp/stump/commit/daad18885c7145252ae0a44cfc57de220cc2fab9)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[b4c4784](https://github.com/stumpapp/stump/commit/b4c4784913816f04b95ca2015710aaea356b3343)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[e58cecf](https://github.com/stumpapp/stump/commit/e58cecf28bfe98af239b554764167f062d4c05ea)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[1d616e1](https://github.com/stumpapp/stump/commit/1d616e18dbd08495c54796d0cb73d769dc97213e)]


<a name="0.0.6"></a>
## 0.0.6 (2024-09-06)

### Added

- ✨ Broader image support for file serving ([#419](https://github.com/stumpapp/stump/issues/419)) [[38ffe05](https://github.com/stumpapp/stump/commit/38ffe0511e413eb7d8388a21ae3a49989287f3a8)]
- 👷‍♂️ Use &#x60;buildah&#x60; in docker CI workflows ([#425](https://github.com/stumpapp/stump/issues/425)) [[afe389c](https://github.com/stumpapp/stump/commit/afe389ca8259d02fce7cb9415e2fe4de22aeae66)]
- 👷‍♂️ Switch to &#x60;podman&#x60; and introduce better caching ([#416](https://github.com/stumpapp/stump/issues/416)) [[6a16235](https://github.com/stumpapp/stump/commit/6a16235bd4f1552d285c39e4b150c7b5a189ad32)]
- ✨ Avif file serving support ([#417](https://github.com/stumpapp/stump/issues/417)) [[7df8738](https://github.com/stumpapp/stump/commit/7df8738a8c9e6bc60f25468ee29d39f9e4d53d69)]
- 👷‍♂️ Restore self-hosted runner for certain CI tasks ([#405](https://github.com/stumpapp/stump/issues/405)) [[4cdf471](https://github.com/stumpapp/stump/commit/4cdf471f0672c1a2d71c7ed6543412e1fd6f6fcd)]
- ✨ Support AVIF image format ([#385](https://github.com/stumpapp/stump/issues/385)) [[09ca1a9](https://github.com/stumpapp/stump/commit/09ca1a9a543789e3bf6abf2b8325c3ee2513be59)]

### Changed

- ⬇️ Downgrade &#x60;zip&#x60; crate to &#x60;1.1.3&#x60; ([#435](https://github.com/stumpapp/stump/issues/435)) [[fe35819](https://github.com/stumpapp/stump/commit/fe35819dc01208673dada3e485fca2acd2f65ba1)]
- ⬆️ Update dependencies ([#433](https://github.com/stumpapp/stump/issues/433)) [[ebbb8e5](https://github.com/stumpapp/stump/commit/ebbb8e509237d4ed4aa5f0b83300dc8e77212da7)]
- 📌 Pin &#x60;@icons-pack/react-simple-icons&#x60; to &#x60;9.1.0&#x60; ([#403](https://github.com/stumpapp/stump/issues/403)) [[6bc7792](https://github.com/stumpapp/stump/commit/6bc7792e9bbee9b55b34c961dda6dd59113e5d96)]
- ⏪ Revert AVIF image support ([#409](https://github.com/stumpapp/stump/issues/409)) [[3ea2804](https://github.com/stumpapp/stump/commit/3ea2804ee822b641966e02ea72a4873238447ecb)]
- ♻️ Implement a config macro to simplify &#x60;stump_config.rs&#x60; ([#397](https://github.com/stumpapp/stump/issues/397)) [[3a480f3](https://github.com/stumpapp/stump/commit/3a480f3441ed890aad9823f2e05cbaf5ca00a38a)]
- 💄 Improve light theme palette and refactor design system ([#402](https://github.com/stumpapp/stump/issues/402)) [[8102321](https://github.com/stumpapp/stump/commit/8102321fd35c5b0145bd44d0f754da126d3b99ee)]

### Fixed

- 💚 Fix multi-tag docker builds [[d663f5c](https://github.com/stumpapp/stump/commit/d663f5c621ca2c252381459345890bfdabc01565)]
- 🐛 Fix max-depth for collection-priority libraries ([#432](https://github.com/stumpapp/stump/issues/432)) [[558721a](https://github.com/stumpapp/stump/commit/558721a8f07739c38d8d828a4589442f8f148fad)]
- 🐛 Fix emailer form validation and update endpoint ([#430](https://github.com/stumpapp/stump/issues/430)) [[ce173a2](https://github.com/stumpapp/stump/commit/ce173a21d83fbf4666097ae84373cad3442f5c46)]
- 💚 Fix docker build push ([#424](https://github.com/stumpapp/stump/issues/424)) [[bef46c8](https://github.com/stumpapp/stump/commit/bef46c809a75fa3dd8559dbee763b9d4ec50804b)]
- 🐛 Fix regression in scanner for root-level series ([#423](https://github.com/stumpapp/stump/issues/423)) [[03ff5e0](https://github.com/stumpapp/stump/commit/03ff5e0faf0e44e58714788cceeb92bb42458e19)]
- 🐛 Fix OPDS thumbnail endpoint ([#414](https://github.com/stumpapp/stump/issues/414)) [[77b4635](https://github.com/stumpapp/stump/commit/77b4635c4ddb7fb1035929d4c0da86751a777f2f)]
- 🐛 Fix book titles in entity cards ([#412](https://github.com/stumpapp/stump/issues/412)) [[96ea14f](https://github.com/stumpapp/stump/commit/96ea14f95b5ee0ecea4d3e9c796e5f063e4bc149)]
- 💚 Fix &#x60;runs-on&#x60; for docker build workflows ([#407](https://github.com/stumpapp/stump/issues/407)) [[afd42e9](https://github.com/stumpapp/stump/commit/afd42e92dd6f4983ea76fdeb678413c07ccfdc6e)]
- 🐛 Fix invalid SQL for library stats query ([#401](https://github.com/stumpapp/stump/issues/401)) [[362e85f](https://github.com/stumpapp/stump/commit/362e85f304704d6add7f06c55a6dbda8887d360f)]

### Miscellaneous

- 🌐 Update translations ([#434](https://github.com/stumpapp/stump/issues/434)) [[ceb2aa1](https://github.com/stumpapp/stump/commit/ceb2aa1621a46b7629c4decb829424f97ab480bf)]
- 🌐 Update translations ([#418](https://github.com/stumpapp/stump/issues/418)) [[c1d20fe](https://github.com/stumpapp/stump/commit/c1d20feee75e42900bf7fe9acca2e42105460411)]
- 📝 Update docs for broken demo ([#421](https://github.com/stumpapp/stump/issues/421)) [[a5fa8f5](https://github.com/stumpapp/stump/commit/a5fa8f53bd890a7ef488cc6c5b4e1e61108ea9f3)]
- 🌐 New translations ([#411](https://github.com/stumpapp/stump/issues/411)) [[7d6b704](https://github.com/stumpapp/stump/commit/7d6b704c60f2bd6c6a444bb22df5e06e0c98717c)]
- 📝 Add binary links to documentation site ([#404](https://github.com/stumpapp/stump/issues/404)) [[17ef33b](https://github.com/stumpapp/stump/commit/17ef33b6e5a517031d460d421e56ff80e73088df)]
- 🔨 Fix docker &#x60;dav1d&#x60; shared library linking  ([#408](https://github.com/stumpapp/stump/issues/408)) [[a8ef2a4](https://github.com/stumpapp/stump/commit/a8ef2a48d895e3beb007d31c401a71d41e9f3977)]
- 🌐 New translations ([#398](https://github.com/stumpapp/stump/issues/398)) [[862ff63](https://github.com/stumpapp/stump/commit/862ff63a8cdac700170d26ffc264591767954ae6)]


<a name="0.0.5"></a>
## 0.0.5 (2024-08-14)

### Added

- 👷‍♂️ Remote duplicate rust cache action in CI ([#396](https://github.com/stumpapp/stump/issues/396)) [[dddb298](https://github.com/stumpapp/stump/commit/dddb298bb794f0c6048e281af02c2a2c73f679d2)]
- ✅ Add tests to improve coverage ([#394](https://github.com/stumpapp/stump/issues/394)) [[7d6c289](https://github.com/stumpapp/stump/commit/7d6c289220a2ad9cbd49605b2af81950e39e6ec5)]
- 👷‍♂️ Fix codecov upload conditions in CI ([#395](https://github.com/stumpapp/stump/issues/395)) [[4b4dcb1](https://github.com/stumpapp/stump/commit/4b4dcb14ed420ab4adc25706b672cafff1d1e34b)]
- ✨ Add &#x60;OpenDyslexic&#x60; font and pave way to support other fonts ([#386](https://github.com/stumpapp/stump/issues/386)) [[1a0b76d](https://github.com/stumpapp/stump/commit/1a0b76d8090084f98f904c1d51cd5c404e8c38bc)]
- 👷‍♂️ Add &#x60;macOS&#x60; platform to binary release workflow ([#374](https://github.com/stumpapp/stump/issues/374)) [[7fc059f](https://github.com/stumpapp/stump/commit/7fc059fd3857015e3eded2bf8451520dd57e5c11)]
- ✅ Add core tests to improve coverage ([#370](https://github.com/stumpapp/stump/issues/370)) [[c73dd31](https://github.com/stumpapp/stump/commit/c73dd31e39e968df394a4ecdf297696215b93c47)]
- ✨ Page dimensions analysis task ([#349](https://github.com/stumpapp/stump/issues/349)) [[3f447d5](https://github.com/stumpapp/stump/commit/3f447d56a83a7652bdc2a9c602f80c227577dde2)]
- ✨ Historical read progress tracking ([#340](https://github.com/stumpapp/stump/issues/340)) [[e355932](https://github.com/stumpapp/stump/commit/e355932d021670cc01b4a19de3e370326ad370c3)]

### Fixed

- 🐛 Fix 422 error relating to invalid user permission ([#389](https://github.com/stumpapp/stump/issues/389)) [[7c44eb9](https://github.com/stumpapp/stump/commit/7c44eb904bab1778481f67327d700c5c717a2c2f)]
- 🐛 Fix missing scrollbar in table component ([#382](https://github.com/stumpapp/stump/issues/382)) [[1b5cc1b](https://github.com/stumpapp/stump/commit/1b5cc1bce975f8e1fbdc748987c1d5af528d997d)]
- 🐛 Fix various thumbnail generation issues ([#381](https://github.com/stumpapp/stump/issues/381)) [[7f09503](https://github.com/stumpapp/stump/commit/7f0950390259478c23ffe015ba61e4018586a420)]
- ✏️ Fix infered typo ([#379](https://github.com/stumpapp/stump/issues/379)) [[6f2b3d9](https://github.com/stumpapp/stump/commit/6f2b3d9516893acabd6db68167cc0cd020afa47f)]
- 🐛 Fix bug in &#x60;WebpProcessor::generate&#x60; ([#380](https://github.com/stumpapp/stump/issues/380)) [[d59d547](https://github.com/stumpapp/stump/commit/d59d547d9bc87fe111c53c335f5cb9f6cc0d72ab)]
- 🐛 Fix basic auth password parsing breaking on : character ([#375](https://github.com/stumpapp/stump/issues/375)) [[2f8d53a](https://github.com/stumpapp/stump/commit/2f8d53a9cfa76b0b3aa8fdbec0962926c1a144ab)]

### Miscellaneous

-  👷 Make codecov run on pushes to develop as well ([#392](https://github.com/stumpapp/stump/issues/392)) [[6161b49](https://github.com/stumpapp/stump/commit/6161b4970b4cbf6a08520bb63bb3ca20304c8262)]
- 🌐 Update translations ([#390](https://github.com/stumpapp/stump/issues/390)) [[4b375bf](https://github.com/stumpapp/stump/commit/4b375bf341aa747a9db839fa7c8d11b06f1dc5d6)]
- 🩹 Fix path filter on push ([#388](https://github.com/stumpapp/stump/issues/388)) [[cb837c5](https://github.com/stumpapp/stump/commit/cb837c55729228c9cc164de338f482328a1c0a8b)]
- 🔨 Fix cargo watch tooling ([#387](https://github.com/stumpapp/stump/issues/387)) [[b7e5771](https://github.com/stumpapp/stump/commit/b7e5771fdf189ad77823ddc5f889d1a4ae2daec4)]
- 🔨 Update docker-compose example to remove version ([#373](https://github.com/stumpapp/stump/issues/373)) [[6bba9f9](https://github.com/stumpapp/stump/commit/6bba9f92170f16fe735611edc5a2377612d7e25c)]
-  👷 Release server binary ([#369](https://github.com/stumpapp/stump/issues/369)) [[ac0d723](https://github.com/stumpapp/stump/commit/ac0d723e4b519aa5680e36535877905521db78dd)]
- 🌐 New translations ([#368](https://github.com/stumpapp/stump/issues/368)) [[d71fc24](https://github.com/stumpapp/stump/commit/d71fc240fd8d6e7a8823da15c26f824bf390c4a5)]
-  👷 Add code coverage tracking ([#366](https://github.com/stumpapp/stump/issues/366)) [[5fa2695](https://github.com/stumpapp/stump/commit/5fa2695bc5f22e60a0a853c718c3ba90beca39ec)]
-  Merge remote-tracking branch &#x27;origin/main&#x27; into develop [[f63a213](https://github.com/stumpapp/stump/commit/f63a21310766d05e732269f101833dd391be1d54)]
-  Merge pull request [#360](https://github.com/stumpapp/stump/issues/360) from stumpapp/experimental [[f38ce38](https://github.com/stumpapp/stump/commit/f38ce385a3adfbcd31cbbd5daa240b0c516d3848)]
-  Merge branch &#x27;develop&#x27; into experimental [[861eab6](https://github.com/stumpapp/stump/commit/861eab607d48efc7138f4b95343ae7f9415fdc09)]
- 🌐 New Translations ([#363](https://github.com/stumpapp/stump/issues/363)) [[c29d18f](https://github.com/stumpapp/stump/commit/c29d18f7b54436c6dcc24af625057e969cca4317)]
- 🍒 Port DB error fix during media analysis [[0177f06](https://github.com/stumpapp/stump/commit/0177f06b0cc1561faaa708a725118b28ad4f6ae2)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[4fdc5d3](https://github.com/stumpapp/stump/commit/4fdc5d3e7cc27bb59004a7f61b20b2c8dcae63f9)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[0bf0ec9](https://github.com/stumpapp/stump/commit/0bf0ec94f057462805d1e15ab1ab2b727f494e84)]


<a name="0.0.4"></a>
## 0.0.4 (2024-07-11)

### Added

- ✅ Improve coverage testing and filesystem coverage ([#351](https://github.com/stumpapp/stump/issues/351)) [[efbae49](https://github.com/stumpapp/stump/commit/efbae490993ca691b3e960612b513cec6e646efb)]
- ✨ Delete job-associated logs and small QOL changes ([#348](https://github.com/stumpapp/stump/issues/348)) [[5d00c20](https://github.com/stumpapp/stump/commit/5d00c207ea819fd6ef5f06f7752f691c8dbcc419)]
- ✨ Image analysis job ([#307](https://github.com/stumpapp/stump/issues/307)) [[8a8bd86](https://github.com/stumpapp/stump/commit/8a8bd867e740640745ec464d848d9ff9b0c312fb)]
- ✨ Support grid and table layouts ([#322](https://github.com/stumpapp/stump/issues/322)) [[2f1b085](https://github.com/stumpapp/stump/commit/2f1b085cad3cedec30d421b11b4d2b7ac9d0d1dd)]
- ✨ Email to device ([#296](https://github.com/stumpapp/stump/issues/296)) [[f5e5a09](https://github.com/stumpapp/stump/commit/f5e5a09a5e7be2e32ad725ba81efc8ef41fc14a8)]

### Changed

- 💄 Fix large button [[32532c0](https://github.com/stumpapp/stump/commit/32532c0bd181652a76f8fca9c8fd95723c7434e5)]
- 🚨 Fix type mismatch [[b049668](https://github.com/stumpapp/stump/commit/b049668af549af5a3190b78c8553a6d697ae7f8d)]
- 🚨 Fix compilation error in test [[71a4cd0](https://github.com/stumpapp/stump/commit/71a4cd065d61537f2837ab0e79188ae100aa501a)]

### Fixed

- 🐛 Focus EPUB.js iframe each location change ([#359](https://github.com/stumpapp/stump/issues/359)) [[1ce33e8](https://github.com/stumpapp/stump/commit/1ce33e8f1754005c2a3f4c5157e3b438b8a426a8)]
- 🐛 Fix first visit API URL determination ([#358](https://github.com/stumpapp/stump/issues/358)) [[d2b8ed4](https://github.com/stumpapp/stump/commit/d2b8ed47992de88dd1267478e0adf1f85d5d6aba)]
- 🐛 Fix DB error during media analysis ([#354](https://github.com/stumpapp/stump/issues/354)) [[73efc83](https://github.com/stumpapp/stump/commit/73efc8308f3ce14a390f35233a8aed0dec462ea5)]
- 🐛 Fix nested file structure support for ZIP/RAR format ([#353](https://github.com/stumpapp/stump/issues/353)) [[3aa02a7](https://github.com/stumpapp/stump/commit/3aa02a7ae51f521bcfde0e46aa76353432ed79af)]
- 🐛 Fix OPDS path detection regression ([#350](https://github.com/stumpapp/stump/issues/350)) [[52092c6](https://github.com/stumpapp/stump/commit/52092c636619719f9168e0989faeb52783ffd384)]

### Miscellaneous

-  Merge pull request [#365](https://github.com/stumpapp/stump/issues/365) from stumpapp/release/v0.0.4 [[c0c4267](https://github.com/stumpapp/stump/commit/c0c4267c987045b16ad16a49e355565463b22339)]
- 🌐 Update translations ([#352](https://github.com/stumpapp/stump/issues/352)) [[09cae5b](https://github.com/stumpapp/stump/commit/09cae5b875a00ce00d64354dcae04c0e093100de)]
- 🌐 Update translations ([#345](https://github.com/stumpapp/stump/issues/345)) [[755403e](https://github.com/stumpapp/stump/commit/755403e01113c54a09aee9a9b514d7261d31eec8)]
-  Merge pull request [#342](https://github.com/stumpapp/stump/issues/342) from stumpapp/experimental [[2d5fac5](https://github.com/stumpapp/stump/commit/2d5fac55be4d82fe56d1ea99c98471d9b98771c4)]
-  Merge branch &#x27;develop&#x27; into experimental [[3c0f2d4](https://github.com/stumpapp/stump/commit/3c0f2d4d87f2249d05fb23b308f63e138f3f3d3d)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[8c48560](https://github.com/stumpapp/stump/commit/8c485602a97d2c2f996dba455d2e83b07100b34f)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[707b9d0](https://github.com/stumpapp/stump/commit/707b9d0c0e6e62463369834e519a45d1ac3311cd)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[1108406](https://github.com/stumpapp/stump/commit/1108406c92a97e823ffbca4f4d263033bc3ec033)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[6c52759](https://github.com/stumpapp/stump/commit/6c52759da9a9f2d7ad05608dcdbe7747eafd236b)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[8b4ffaf](https://github.com/stumpapp/stump/commit/8b4ffaf75d2a00d1727f61ad8324f378af47495c)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[8c431e8](https://github.com/stumpapp/stump/commit/8c431e8dfdc9292e37ae072d7045627c6be460c8)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[aada56e](https://github.com/stumpapp/stump/commit/aada56e6f942125d46decac3c04d1fc2e2b8dc21)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[ddb5e16](https://github.com/stumpapp/stump/commit/ddb5e16473c1de8d7149abe4e4a959980c049373)]


<a name="0.0.3"></a>
## 0.0.3 (2024-05-13)

### Added

- ✅ Fix stump_config tests ([#331](https://github.com/stumpapp/stump/issues/331)) [[a98f86f](https://github.com/stumpapp/stump/commit/a98f86f31fd8ce9c7b55ed26b6f5068dfe33c8e1)]

### Fixed

- ✏️ Fix dead links ([#337](https://github.com/stumpapp/stump/issues/337)) [[a46fca4](https://github.com/stumpapp/stump/commit/a46fca42a246f9eef78ef1409581e4b4d56a234f)]
- 🐛 Allow canceling islanded jobs [[dcedea4](https://github.com/stumpapp/stump/commit/dcedea47210488c5fa3ca2de493e5228ecb3d664)]
- 🐛 Fix paged reader oversized height [[de86463](https://github.com/stumpapp/stump/commit/de864637956f1b7d30ab80d648769785361a4f3e)]
- 🐛 Fix &#x60;check-for-update&#x60; false positive ([#333](https://github.com/stumpapp/stump/issues/333)) [[316cd09](https://github.com/stumpapp/stump/commit/316cd091b8c829c4acf4df00af4e47f86f428db2)]
- 🐛 Fix cast error for file size calculation ([#330](https://github.com/stumpapp/stump/issues/330)) [[5ac5aec](https://github.com/stumpapp/stump/commit/5ac5aec97934bf8dc7760c90ab042c4c9c8d0f38)]
- 🐛 Fix image reader navigation (tablet) ([#329](https://github.com/stumpapp/stump/issues/329)) [[abb00de](https://github.com/stumpapp/stump/commit/abb00de4f43f16ba1cf7d1f2d7858fffcf6e751e)]
- 🐛 Fix inverted swipe handlers in EPUB reader ([#324](https://github.com/stumpapp/stump/issues/324)) [[7be6eda](https://github.com/stumpapp/stump/commit/7be6eda9c649e02b57bfc6a0f8b150124212fff7)]
- 💚 Fix &#x60;yarn&#x60; timeout issues during install step ([#319](https://github.com/stumpapp/stump/issues/319)) [[a71fbe1](https://github.com/stumpapp/stump/commit/a71fbe158ef2ebb7b4404e3dae8cc041988ef09f)]

### Miscellaneous

-  Merge pull request [#335](https://github.com/stumpapp/stump/issues/335) from stumpapp/al/misc-fixes [[a3e8c7b](https://github.com/stumpapp/stump/commit/a3e8c7b268f63f9ef9a13ca04f07fe6fc087b961)]
-  Merge branch &#x27;develop&#x27; into al/misc-fixes [[93c2290](https://github.com/stumpapp/stump/commit/93c2290fb5a9553293fd1d090e6f5434a139d6a1)]
- 🌐 Update translations ([#332](https://github.com/stumpapp/stump/issues/332)) [[bf82e01](https://github.com/stumpapp/stump/commit/bf82e01cc69b7749dd17152905f875c302d45ef9)]
- 🩹 Fix dark styles in light theme ([#326](https://github.com/stumpapp/stump/issues/326)) [[61e6fb4](https://github.com/stumpapp/stump/commit/61e6fb4f1753a4b92f861893301999a181ee0759)]
- 🌐 Update translations ([#318](https://github.com/stumpapp/stump/issues/318)) [[58c168d](https://github.com/stumpapp/stump/commit/58c168dca3c706cf5f835312f968caec391bab4d)]


<a name="0.0.2"></a>
## 0.0.2 (2024-04-21)

### Added

- 🔊 Improve logging during config init [[f1382d4](https://github.com/stumpapp/stump/commit/f1382d4bc3d015658f2d970d69aea2cad886c1be)]
- ✨ Arrangeable sidebar and topbar ([#308](https://github.com/stumpapp/stump/issues/308)) [[09b280f](https://github.com/stumpapp/stump/commit/09b280fefd4b9f7b3a862c2e0d6a141f3b92e6c5)]
- ✅ Add OPDS tests to &#x60;core&#x60; ([#301](https://github.com/stumpapp/stump/issues/301)) [[f130c8b](https://github.com/stumpapp/stump/commit/f130c8beaeb03211a2daf481576ed1bdf8d06fdf)]
- ✅ Update failing tests ([#295](https://github.com/stumpapp/stump/issues/295)) [[7b3d4d9](https://github.com/stumpapp/stump/commit/7b3d4d99fad5877f5eb1c729a56971983408ae0c)]
- ✨ Extract age rating meta for EPUB files ([#291](https://github.com/stumpapp/stump/issues/291)) [[46e34f2](https://github.com/stumpapp/stump/commit/46e34f294255d211cbd22f53c8e29beed5c4840b)]
- ✨ Search entire EPUB text and vertical scroll reader ([#278](https://github.com/stumpapp/stump/issues/278)) [[3108cb7](https://github.com/stumpapp/stump/commit/3108cb76d513e241f08a6881fd10645f9f8a1da9)]
- ✨ Hide libraries from target user(s) ([#271](https://github.com/stumpapp/stump/issues/271)) [[b3f7d16](https://github.com/stumpapp/stump/commit/b3f7d16bddaa43b16cad3a303e89425067c76cc2)]

### Changed

- ⬇️ Downgrade &#x60;react-hook-form&#x60; to &#x60;7.47.0&#x60; ([#316](https://github.com/stumpapp/stump/issues/316)) ([#317](https://github.com/stumpapp/stump/issues/317)) [[1d1c396](https://github.com/stumpapp/stump/commit/1d1c396985800104df4029a37da6eb7a0f4d6803)]
- 🚨 Fix clippy lints [[f82ee09](https://github.com/stumpapp/stump/commit/f82ee0991f1e816102c0f6ab38429ad214b036e8)]
- ⬆️ Pre-0.0.2 housekeeping ([#305](https://github.com/stumpapp/stump/issues/305)) [[724f7e0](https://github.com/stumpapp/stump/commit/724f7e017ea2901829affef81c5e4164c466c8cf)]
- 🚨 Fix React warning for invalid progress prop [[c826678](https://github.com/stumpapp/stump/commit/c8266789bd8ce747a5ff55ce2a747a0529cbd1a5)]
- 🚸 Add prefetching to book/series grid pagination [[2f06b7c](https://github.com/stumpapp/stump/commit/2f06b7cb5a2301784e4296405b3b183682241f1f)]
- 🎨 Isolate &#x60;i18n&#x60; to separate package  ([#272](https://github.com/stumpapp/stump/issues/272)) [[42d97c0](https://github.com/stumpapp/stump/commit/42d97c0d13bf600709efa15f2617e5703e059d6a)]
- 💄 Redesign file explorer and isolate to shared component(s) ([#286](https://github.com/stumpapp/stump/issues/286)) [[1d30084](https://github.com/stumpapp/stump/commit/1d30084d4b6095047c4e8f0d50ad4e35dc4209d0)]
- ♻️ Refactor image readers with more shared logic ([#285](https://github.com/stumpapp/stump/issues/285)) [[a2a49b7](https://github.com/stumpapp/stump/commit/a2a49b73cf3d381f0ad1921cece5c5a4840a8838)]
- ♻️ Scanner and background task rewrite ([#265](https://github.com/stumpapp/stump/issues/265)) [[b589d48](https://github.com/stumpapp/stump/commit/b589d487a4b15508ecf53366473835feabb2e15b)]

### Fixed

- 🐛 Fix query loading navigation arrangements [[b6e312d](https://github.com/stumpapp/stump/commit/b6e312d9327fd3ba4b450ce564e029a4139764d7)]
- 🐛 Add missed permission check for &#x60;file:download&#x60; in &#x60;get_media_file&#x60; [[1bdc664](https://github.com/stumpapp/stump/commit/1bdc6641f833420e865e9ac01680d124f9b68d4e)]
- 🐛 Fix top-bar flex sizing for mobile&quot; [[e03442b](https://github.com/stumpapp/stump/commit/e03442bf33601d326b2b894a4e020bf653f891db)]
- ✏️ Fix typo in README.md ([#294](https://github.com/stumpapp/stump/issues/294)) [[17d8526](https://github.com/stumpapp/stump/commit/17d8526035616c4b2258a0ed9442a3d7a5f42ce3)]
- 🐛 Fix typos from merge [[581110a](https://github.com/stumpapp/stump/commit/581110a1594952b4b1e4998fc2e365c8f81e460f)]

### Miscellaneous

-  Merge pull request [#298](https://github.com/stumpapp/stump/issues/298) from stumpapp/develop [[dfb6bb8](https://github.com/stumpapp/stump/commit/dfb6bb8cb3c87ac1f1517ba2c917277dde916515)]
- 🌐 Update translations ([#306](https://github.com/stumpapp/stump/issues/306)) [[f9d467e](https://github.com/stumpapp/stump/commit/f9d467e56aaf91bc9274ce9465b3fc5e0e4e415c)]
-  Merge pull request [#312](https://github.com/stumpapp/stump/issues/312) from stumpapp/al/0.0.2-fixes [[4beb7b3](https://github.com/stumpapp/stump/commit/4beb7b39474b8e549c9967d35c2fbbcee8c0ffd0)]
- 📝 Update outdated docs pages [[79592dc](https://github.com/stumpapp/stump/commit/79592dc2bf4f80c52edbfb0908c4eaa69dd45d04)]
- 📝 Update README and CONTRIBUTING [[9c89774](https://github.com/stumpapp/stump/commit/9c89774c3f567aaed5be89a2ccee27d2dbb45c90)]
-  0.0.2 bug hunting ([#302](https://github.com/stumpapp/stump/issues/302)) [[cc376ec](https://github.com/stumpapp/stump/commit/cc376ec679bad3a0002d813b3066ac968c1a44fc)]
- 🌐 Update translations ([#303](https://github.com/stumpapp/stump/issues/303)) [[b286339](https://github.com/stumpapp/stump/commit/b286339db45f7f03391d0d63b00894223aba209c)]
- 🌐 Update translations ([#293](https://github.com/stumpapp/stump/issues/293)) [[ba5aaca](https://github.com/stumpapp/stump/commit/ba5aaca82a5faf86b41d2a5cfa140b5dfd5fc159)]
-  Merge pull request [#290](https://github.com/stumpapp/stump/issues/290) from stumpapp/experimental [[65bd3e8](https://github.com/stumpapp/stump/commit/65bd3e8cc9765e7f7d826d272e424cf74fece0be)]
- 🍻 POC EpubJS RN reader ([#289](https://github.com/stumpapp/stump/issues/289)) [[aec4118](https://github.com/stumpapp/stump/commit/aec4118d466ff0d20967232090c49509c3da36e2)]
- 🚧 Mobile App Foundations ([#282](https://github.com/stumpapp/stump/issues/282)) [[d61ab76](https://github.com/stumpapp/stump/commit/d61ab767bb10c4be692521b4cc73be753a5a301d)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[1a5e0d4](https://github.com/stumpapp/stump/commit/1a5e0d4af70c6ae729cf7d7ef198448ce284b993)]
-  👷 Adjust CI workflows ([#275](https://github.com/stumpapp/stump/issues/275)) [[d8e9e4c](https://github.com/stumpapp/stump/commit/d8e9e4c7e4117c9a6dd0c94c52f66370b93a4286)]
-  Merge remote-tracking branch &#x27;origin/develop&#x27; into experimental [[7024792](https://github.com/stumpapp/stump/commit/7024792448a60f2cde6cceb336f74724beefc41e)]
- 🩹 Fix dockerfile for yarn ([#267](https://github.com/stumpapp/stump/issues/267)) [[fd3396a](https://github.com/stumpapp/stump/commit/fd3396af4b2ccb857c86fede0773c068c23f009d)]
- 🧑‍💻 Migrate to Yarn ([#266](https://github.com/stumpapp/stump/issues/266)) [[1128556](https://github.com/stumpapp/stump/commit/11285567cd7c631d3abd37824bfd3ce972508e46)]


<a name="0.0.1"></a>
## 0.0.1 (2024-02-17)

### Added

- ✨ Basic server semver version check [[47a4297](https://github.com/stumpapp/stump/commit/47a4297c571a150a93febede30bf646785bde33c)]
- ✨ API and DB definition for notifier feature ([#264](https://github.com/stumpapp/stump/issues/264)) [[9280e7f](https://github.com/stumpapp/stump/commit/9280e7f3a34159b8e9fb006b66d36cfcbea27a2f)]
- ✨ Upload library/series/book thumbnails ([#249](https://github.com/stumpapp/stump/issues/249))&quot; ([#251](https://github.com/stumpapp/stump/issues/251)) [[e6c1c9e](https://github.com/stumpapp/stump/commit/e6c1c9eb38d441c7502b2ee649e80ae6df223cb8)]
- ✨ Upload library/series/book thumbnails ([#249](https://github.com/stumpapp/stump/issues/249)) [[c50e2c1](https://github.com/stumpapp/stump/commit/c50e2c1647c4d6a37069d2a722add5421cae147a)]
- ✨ Minimally viable smart list functionality ([#241](https://github.com/stumpapp/stump/issues/241)) [[6fbd970](https://github.com/stumpapp/stump/commit/6fbd970a8721c03e3eb3bfcaafbeab3b9647171e)]
- 🔊 Add extra logs to errors in config init ([#237](https://github.com/stumpapp/stump/issues/237)) [[e7fabac](https://github.com/stumpapp/stump/commit/e7fabacf2744b51f59565f68ecbe0320c95e760a)]
- ✨ Support TZ environment variable in entrypoint ([#233](https://github.com/stumpapp/stump/issues/233)) [[bd17be0](https://github.com/stumpapp/stump/commit/bd17be008b7e2c447ec0004c7d59a4e5dd96ec89)]
- ✨ Maximum sessions configuration ([#234](https://github.com/stumpapp/stump/issues/234)) [[4965bd7](https://github.com/stumpapp/stump/commit/4965bd7702ef473c7cb51df76051ea5b7819cab0)]
- ✨ Epub bookmark support ([#226](https://github.com/stumpapp/stump/issues/226)) [[5789102](https://github.com/stumpapp/stump/commit/5789102a5e0f0865c4516e84f8e4431fc6179497)]
- 👷‍♂️ Fix nightly CI for PRs ([#218](https://github.com/stumpapp/stump/issues/218)) [[4a64937](https://github.com/stumpapp/stump/commit/4a649377637e2cc3786df953f2af38d439ee213c)]
- ✨ Book completed toggle button and fix read again button ([#208](https://github.com/stumpapp/stump/issues/208)) [[684a893](https://github.com/stumpapp/stump/commit/684a8932ba735094e500243effe4991e7d5f5eed)]
- ✨ Add ability to clean library ([#199](https://github.com/stumpapp/stump/issues/199)) [[c0bfde7](https://github.com/stumpapp/stump/commit/c0bfde7175bec81e6156deee87904951469f0fe0)]
- ✨ support for arrow key navigation ([#182](https://github.com/stumpapp/stump/issues/182)) [[1df9bf1](https://github.com/stumpapp/stump/commit/1df9bf15c134a2b6647832b3bebffdb23d6614aa)]
- ✨ Account freezing and CLI tool ([#171](https://github.com/stumpapp/stump/issues/171)) [[fab2c97](https://github.com/stumpapp/stump/commit/fab2c979bdefb6173b2b8f5c70a800cce28bfae7)]
- ✨ Select custom thumbnails ([#167](https://github.com/stumpapp/stump/issues/167)) [[a27025b](https://github.com/stumpapp/stump/commit/a27025b363316382796cf4b2ece55d538b7a9cba)]
- ✨ Scheduled scans and user login activity ([#164](https://github.com/stumpapp/stump/issues/164)) [[31ea422](https://github.com/stumpapp/stump/commit/31ea42207efff91d2bfab85623107bf3ec35e0eb)]
- ✨ basic PDF support ([#158](https://github.com/stumpapp/stump/issues/158)) [[5589803](https://github.com/stumpapp/stump/commit/55898031569788c753b5487f404aa6faaaa07937)]
- ✨ support filtering and basic search ([#152](https://github.com/stumpapp/stump/issues/152)) [[3977fd5](https://github.com/stumpapp/stump/commit/3977fd5a6ab79c859336598d1474f6d92d20bb5c)]

### Changed

- ⬆️ Update &#x60;epub-rs&#x60; dep [[96feaaa](https://github.com/stumpapp/stump/commit/96feaaa833fa60cbc32f6de6c0f9b8dffa3cbd13)]
- 🎨 Simplify dockerfile ([#268](https://github.com/stumpapp/stump/issues/268)) [[3ef7a24](https://github.com/stumpapp/stump/commit/3ef7a246fcd289fb33989c12979d6a44713ce460)]
- ⬆️ Upgrade &#x60;unrar&#x60; dependency ([#235](https://github.com/stumpapp/stump/issues/235)) [[1b567ea](https://github.com/stumpapp/stump/commit/1b567ea23591d2724bd8b12dc648e380aefd44c5)]
- 💄 Redesigns and theme options ([#230](https://github.com/stumpapp/stump/issues/230)) [[4038a97](https://github.com/stumpapp/stump/commit/4038a9738e53a043d86c76a566d76756feb969a0)]
- 🎨 General housekeeping ([#225](https://github.com/stumpapp/stump/issues/225)) [[f87a4ad](https://github.com/stumpapp/stump/commit/f87a4adedc5c6a3cbcf0fefb22175c7577cc1294)]
- ♻️ Fix epub reader ugliness  ([#224](https://github.com/stumpapp/stump/issues/224)) [[f933a9d](https://github.com/stumpapp/stump/commit/f933a9d49cf02589efcc65803e1b9861a73fcfe9)]
- 🎨 Refactor core config ([#214](https://github.com/stumpapp/stump/issues/214)) [[58b25d9](https://github.com/stumpapp/stump/commit/58b25d92d404c0e6d1c327622c33ab322dd56881)]
- 🎨 Session cleanup as queueable job ([#201](https://github.com/stumpapp/stump/issues/201)) [[cfee12f](https://github.com/stumpapp/stump/commit/cfee12ff5b7fca2f4ee53627a8d9ced52dfb94ef)]
- ♻️ Various UI refactors and fixes ([#193](https://github.com/stumpapp/stump/issues/193)) [[2021664](https://github.com/stumpapp/stump/commit/2021664b339adb7e37dfd63f45d7ec3b271cec4f)]
- ♻️ refactor default scanner ([#176](https://github.com/stumpapp/stump/issues/176)) [[dbeab79](https://github.com/stumpapp/stump/commit/dbeab790957f6f47c8de6f8d886b70a82d6a4682)]
- 🎨 support regenerate thumbnails from UI and improve mobile friendliness ([#161](https://github.com/stumpapp/stump/issues/161)) [[7048270](https://github.com/stumpapp/stump/commit/7048270703b2af8de4c075737226fdebec18294c)]

### Removed

- 🔥  [[a7cec19](https://github.com/stumpapp/stump/commit/a7cec1925633dc76ad3dcf0fd803bb895aa820f3)]

### Fixed

- 🐛 Fix inverted update check [[a3f50bf](https://github.com/stumpapp/stump/commit/a3f50bff5fc7ef507b9236a4f101792f6a9e8f55)]
- 🐛 Fix invalid date conversion(s) ([#261](https://github.com/stumpapp/stump/issues/261)) [[944fa8f](https://github.com/stumpapp/stump/commit/944fa8fb1393a5bd2cc66e570bd1896fe9bf0c48)]
- 🐛 Fix unbound prefix in generated XML ([#256](https://github.com/stumpapp/stump/issues/256)) [[db51e3c](https://github.com/stumpapp/stump/commit/db51e3cf6f75f58638b5aa2b8edb1aac5b8a0edc)]
- 🐛 Fix opening RAR files with unicode characters ([#253](https://github.com/stumpapp/stump/issues/253)) [[cfa0101](https://github.com/stumpapp/stump/commit/cfa01013d62fe0ce53ccbb7b0fcdf719b6d14253)]
- 🐛 Fix &#x60;reqwest&#x60; features ([#252](https://github.com/stumpapp/stump/issues/252)) [[22110a5](https://github.com/stumpapp/stump/commit/22110a566084d482cdc1a4404305b70bb7e96922)]
- 🐛 Fix effect in table config drawer [[ddaf40d](https://github.com/stumpapp/stump/commit/ddaf40d6ee2bc0661bf78dd4508865ef3194f61a)]
- 🐛 Render &#x60;SmartListRouter&#x60; outside of development ([#247](https://github.com/stumpapp/stump/issues/247)) [[e05217e](https://github.com/stumpapp/stump/commit/e05217e2c788d92bd6f49f8bba3ebafcb6f53780)]
- 🐛 Fix ul text color in EPUB reader ([#244](https://github.com/stumpapp/stump/issues/244)) [[b5cf08c](https://github.com/stumpapp/stump/commit/b5cf08c0074bc43e861bfd77c72f93694e4cd973)]
- 🐛 Update previously missing when found ([#240](https://github.com/stumpapp/stump/issues/240)) [[97f8212](https://github.com/stumpapp/stump/commit/97f8212336e2f5169fd40938d14b12d20d5f3b83)]
- 🐛 Fix rendering of certain settings links ([#232](https://github.com/stumpapp/stump/issues/232)) [[217fe6b](https://github.com/stumpapp/stump/commit/217fe6b146aea6e24eea3d6dec9c61d6f0c1131e)]
- 🐛 Fix page slice preloading and toolbar initial offset ([#217](https://github.com/stumpapp/stump/issues/217)) [[ce3194b](https://github.com/stumpapp/stump/commit/ce3194bf9a0dbee13cf40b5047d1aaada6417adc)]
- 🐛 Add background to aside first child in SideBar ([#221](https://github.com/stumpapp/stump/issues/221)) [[c19f681](https://github.com/stumpapp/stump/commit/c19f68144970ddc36a1210fcf905f02a11bed122)]
- 🐛 Only initialize WAL once ([#216](https://github.com/stumpapp/stump/issues/216)) [[5c4bf87](https://github.com/stumpapp/stump/commit/5c4bf877a21380506fa9a1e635b8850a681ca43f)]
- 🐛 Only set journal_mode when explicitly set ([#215](https://github.com/stumpapp/stump/issues/215)) [[881b5cf](https://github.com/stumpapp/stump/commit/881b5cfcde56403f90513675a06422363a5aa311)]
- 🐛 Invalid query method for setting journal_mode ([#212](https://github.com/stumpapp/stump/issues/212)) [[e676cb6](https://github.com/stumpapp/stump/commit/e676cb63a8dea98c935b552c4c3216dddcdd27a5)]
- 🐛 Fix hotkey bug in image reader ([#205](https://github.com/stumpapp/stump/issues/205)) [[1764c36](https://github.com/stumpapp/stump/commit/1764c361db6ba5bc51ee1a7ee45ea020485b37cf)]
- 🐛 Attempt to unset invalid or otherwise bad cookies ([#200](https://github.com/stumpapp/stump/issues/200)) [[7be07ec](https://github.com/stumpapp/stump/commit/7be07ec6803b50f16242233090ca6da1f204b61d)]
- 💚 Update runner name ([#192](https://github.com/stumpapp/stump/issues/192)) [[1a4379c](https://github.com/stumpapp/stump/commit/1a4379cd441eac444cb50a4945b42c7251417242)]
- 🐛 Fix no server owner after migration ([#188](https://github.com/stumpapp/stump/issues/188)) [[846df2b](https://github.com/stumpapp/stump/commit/846df2b37b0b6c4be32d0bbabf557e3c1abe98f4)]
- 🐛 Add cascade to series metadata ([#172](https://github.com/stumpapp/stump/issues/172)) [[f127bb7](https://github.com/stumpapp/stump/commit/f127bb7d88166a3e53211c380579b284205a33ee)]
- 🐛 Fix entrypoint.sh adduser and addgroup commands ([#160](https://github.com/stumpapp/stump/issues/160)) [[ce250ef](https://github.com/stumpapp/stump/commit/ce250ef8c61bac9f71540f8a7196ca0f9d16323b)]
- 🐛 fix autoclosing drawer ([#157](https://github.com/stumpapp/stump/issues/157)) [[22563b5](https://github.com/stumpapp/stump/commit/22563b5be3350fbb70c94594fc9a828a288bd744)]

### Miscellaneous

-  Merge pull request [#273](https://github.com/stumpapp/stump/issues/273) from stumpapp/develop [[5162f0d](https://github.com/stumpapp/stump/commit/5162f0dd6321b1b2dff5ec8d10ac17f439727da1)]
-  Merge pull request [#270](https://github.com/stumpapp/stump/issues/270) from stumpapp/al/version-checker [[d686956](https://github.com/stumpapp/stump/commit/d6869565131ec718021d694bb7d6e91e3e00cdf5)]
- 🌐 Update translations ([#231](https://github.com/stumpapp/stump/issues/231)) [[4650583](https://github.com/stumpapp/stump/commit/46505838d1ddc7e03c8a7045345ee570bee173b2)]
-  👷 Define release workflow ([#263](https://github.com/stumpapp/stump/issues/263)) [[96b29fe](https://github.com/stumpapp/stump/commit/96b29fe0e3178493bd0ca616ca28da3adb36f5c8)]
-  Merge pull request [#250](https://github.com/stumpapp/stump/issues/250) from stumpapp/develop [[bca5620](https://github.com/stumpapp/stump/commit/bca5620fc4f00e154a7eb5e5a4951dcc62643654)]
-  Merge branch &#x27;main&#x27; into develop [[7b6c729](https://github.com/stumpapp/stump/commit/7b6c72928e9cc55aac1404f66a6030e6625a4848)]
- 🧑‍💻 Remove moonrepo ([#257](https://github.com/stumpapp/stump/issues/257)) [[0c29791](https://github.com/stumpapp/stump/commit/0c29791bddc9217df2447638eb43e84a0304895c)]
-  Merge pull request [#238](https://github.com/stumpapp/stump/issues/238) from stumpapp/develop [[228ecd6](https://github.com/stumpapp/stump/commit/228ecd663815bd6835619c73eabdf932feda6a70)]
- 🌐 Update translations ([#223](https://github.com/stumpapp/stump/issues/223)) [[4c031d8](https://github.com/stumpapp/stump/commit/4c031d85dbc80564ee92e0874daae42cc020dda1)]
-  Merge pull request [#222](https://github.com/stumpapp/stump/issues/222) from stumpapp/develop [[dde5b8f](https://github.com/stumpapp/stump/commit/dde5b8f9f5fdb60e74eb5c8ef26b4e4e04211715)]
- 🔨 Modify scripts to support building on windows ([#211](https://github.com/stumpapp/stump/issues/211)) [[563313c](https://github.com/stumpapp/stump/commit/563313cd5ea2ce12a8a8f49b9176dcbd8b52fce2)]
- 🌐 Update translations ([#198](https://github.com/stumpapp/stump/issues/198)) [[7c33b12](https://github.com/stumpapp/stump/commit/7c33b12a47bb0ad20529c2354478bc6bb46e1f95)]
- 🌐 Update translations ([#185](https://github.com/stumpapp/stump/issues/185)) [[bc566ae](https://github.com/stumpapp/stump/commit/bc566ae666c6dc14162998e24eba2c8d7217ea64)]
-  Merge pull request [#190](https://github.com/stumpapp/stump/issues/190) from stumpapp/develop [[5fe3980](https://github.com/stumpapp/stump/commit/5fe3980b7c488f9cd26ba098d193d384ff8aa8d2)]
- 🚧 Book clubs and user permissions ([#186](https://github.com/stumpapp/stump/issues/186)) [[c9571a3](https://github.com/stumpapp/stump/commit/c9571a37bc08e847ed8ddf40fa1060207833fa77)]
- 🍻 Update JS dependencies ([#178](https://github.com/stumpapp/stump/issues/178)) [[730423d](https://github.com/stumpapp/stump/commit/730423d6ce2149c183a767f8836064e8bb1704ea)]
- 🚧 Add integrations crate ([#175](https://github.com/stumpapp/stump/issues/175)) [[3dcddd0](https://github.com/stumpapp/stump/commit/3dcddd010850ed425f14dcdd2c074592a77a68ea)]
-  Merge pull request [#170](https://github.com/stumpapp/stump/issues/170) from stumpapp/develop [[5d3b1f6](https://github.com/stumpapp/stump/commit/5d3b1f67699950d65a656bbd6cde7e255ed6f2ff)]
- 🌐 Update translations ([#165](https://github.com/stumpapp/stump/issues/165)) [[2d736b6](https://github.com/stumpapp/stump/commit/2d736b6443b7bd583957be7cb0d20693163bc010)]
- 🌐 New Crowdin translations ([#155](https://github.com/stumpapp/stump/issues/155)) [[f208c08](https://github.com/stumpapp/stump/commit/f208c08a6d23cb9b6521381b99d273f571d9ea29)]
- 📝 Update README and CONTRIBUTING [[88253be](https://github.com/stumpapp/stump/commit/88253beaad37a7ad016b12d76a977c127bf439b3)]
-  Update README.md ([#154](https://github.com/stumpapp/stump/issues/154)) [[08a2829](https://github.com/stumpapp/stump/commit/08a2829c5f135bfd7dbf233b2ff23d6191fa702e)]
-  bug(core): fix seg fault, use debian for base docker image ([#150](https://github.com/stumpapp/stump/issues/150)) [[4f10443](https://github.com/stumpapp/stump/commit/4f10443db55d21f3e0204ea72c3ecdddca7fd9a3)]
-  bug(core): fix alphanumeric sorting ([#149](https://github.com/stumpapp/stump/issues/149)) [[b7cb4bc](https://github.com/stumpapp/stump/commit/b7cb4bc058f6656f8664c19d6477523853b37feb)]
-  New Crowdin updates ([#145](https://github.com/stumpapp/stump/issues/145)) [[e22ea81](https://github.com/stumpapp/stump/commit/e22ea816c0b5c614e6ba5ebebbe8b81482f63e31)]
-  separate thumbnail generation and other job manager improvements ([#148](https://github.com/stumpapp/stump/issues/148)) [[2ef6c7b](https://github.com/stumpapp/stump/commit/2ef6c7b20adad9a697223775547d33a3d36d871b)]
-  Merge pull request [#147](https://github.com/stumpapp/stump/issues/147) from stumpapp/al/fix-docker-compilation [[171db11](https://github.com/stumpapp/stump/commit/171db11856f0c8effde950ab346c96c67afffd10)]
-  update prisma, add recursion limit [[ca8d59b](https://github.com/stumpapp/stump/commit/ca8d59be9c2cd1f72812060eec9fe411477d33a9)]
-  Merge pull request [#144](https://github.com/stumpapp/stump/issues/144) from stumpapp/develop [[b052513](https://github.com/stumpapp/stump/commit/b05251394adb68a1a9377a8a9e18d05f71ac818f)]
-  fix: explorer shows wrong path on refresh ([#143](https://github.com/stumpapp/stump/issues/143)) [[00e9521](https://github.com/stumpapp/stump/commit/00e95215af8638108004b527d6a9719f714da797)]
-  feat!: basic metadata support ([#141](https://github.com/stumpapp/stump/issues/141)) [[ac8b25a](https://github.com/stumpapp/stump/commit/ac8b25a58d6a550487e8a850534c3f54a7d064d3)]
-  New Crowdin updates ([#140](https://github.com/stumpapp/stump/issues/140)) [[1c55d9e](https://github.com/stumpapp/stump/commit/1c55d9e002a11efd8b74b81139eac8b18faf977c)]
-  Update Crowdin configuration file [[aa7c56b](https://github.com/stumpapp/stump/commit/aa7c56b5b00733784b246b858d337353c1fccf54)]
-  feat: RAR support (fix Windows) ([#138](https://github.com/stumpapp/stump/issues/138)) [[49b3db5](https://github.com/stumpapp/stump/commit/49b3db592a35a683e9bb66f0ada639d296165864)]
-  chore: add missing migration ([#136](https://github.com/stumpapp/stump/issues/136)) [[f842437](https://github.com/stumpapp/stump/commit/f84243790d76458f8ddc0dd5504a0d12160d7ffa)]
-  feat: thumbnail options + reorganize fs with traits ([#134](https://github.com/stumpapp/stump/issues/134)) [[835d96e](https://github.com/stumpapp/stump/commit/835d96efb478839b85932d4caf8b9742cd636791)]
-  feat: create and delete user ([#131](https://github.com/stumpapp/stump/issues/131)) [[594016a](https://github.com/stumpapp/stump/commit/594016aad367f612b7e03066a4ab52e88c8dcc08)]
-  chore(dev): loosen pre-commit hook [[9059b31](https://github.com/stumpapp/stump/commit/9059b31c28fcf30b14272183d7074f9b37a13a26)]
-  Merge pull request [#124](https://github.com/stumpapp/stump/issues/124) from aaronleopold/develop [[62c1fd1](https://github.com/stumpapp/stump/commit/62c1fd15789d5ca0421553810a33a2ad9d5caff7)]
-  feat: epub progress tracking ([#121](https://github.com/stumpapp/stump/issues/121)) [[8960e4f](https://github.com/stumpapp/stump/commit/8960e4faa0f24b2bd026004f4e5d698d0d9f53f0)]
-  feat: migrate off chakra ([#118](https://github.com/stumpapp/stump/issues/118)) [[736975f](https://github.com/stumpapp/stump/commit/736975feff246272c416692726271788955e733c)]
-  chore(docs): bring docs back into monorepo [#117](https://github.com/stumpapp/stump/issues/117) [[42724d0](https://github.com/stumpapp/stump/commit/42724d0494fe9c4beb9d9653b89139de71d58364)]
-  small fixes and remove cringe [[5020c20](https://github.com/stumpapp/stump/commit/5020c209d182faa57a817a748299a3615da5eb05)]
-  move docs back into monorepo, use nextra instead [[6ba0a63](https://github.com/stumpapp/stump/commit/6ba0a6379b6008ecb448032b750388b2343a17af)]
-  nextra template added [[3c5d952](https://github.com/stumpapp/stump/commit/3c5d9529bcd928787c2e6f0e183d4329bada0137)]
-  Merge pull request [#108](https://github.com/stumpapp/stump/issues/108) from dancamdev/navigation-fix [[43a77c0](https://github.com/stumpapp/stump/commit/43a77c0c60fef570413d761d652a661a5a049642)]
-  Merge pull request [#109](https://github.com/stumpapp/stump/issues/109) from aaronleopold/al/ci-fix [[196595c](https://github.com/stumpapp/stump/commit/196595c097d32f271eeef76e458fe23bfaf01e48)]
-  y [[baae55f](https://github.com/stumpapp/stump/commit/baae55f8cfd474c6498f6f7e021e939c1e2a66d6)]
-  interface: fix navigation buttons [[f5fa4dc](https://github.com/stumpapp/stump/commit/f5fa4dcdf0550bae8286a1b8b2ca69bcadfc61f3)]
-  fix(maybe lol): limit concurrency [#103](https://github.com/stumpapp/stump/issues/103) [[849d472](https://github.com/stumpapp/stump/commit/849d472aecd02cfcd28008138e4c25a3dd2aa795)]
-  use better name [[106a352](https://github.com/stumpapp/stump/commit/106a3520340fb73b3e62330c85066742ba77e635)]
-  limit concurrency [[5f63a36](https://github.com/stumpapp/stump/commit/5f63a369d2c050a2426d80dbbcffca4c716d10ab)]
-  chore: update main with latest develop [#100](https://github.com/stumpapp/stump/issues/100) [[bb67ec2](https://github.com/stumpapp/stump/commit/bb67ec2105655fdc3219fd5d86ba997c8ac960b7)]
-  feat(ci): add discord action ([#101](https://github.com/stumpapp/stump/issues/101)) [[fd0feed](https://github.com/stumpapp/stump/commit/fd0feedadb9178ee3e6079ef3374c54965e81ca3)]
-  fix: load epub cover with missing metadata and misc improvements ([#99](https://github.com/stumpapp/stump/issues/99)) [[3164585](https://github.com/stumpapp/stump/commit/31645858674f63f143f3a4aaf9b6f0a8fc34627a)]
-  chore(ci): use self-hosted runner ([#92](https://github.com/stumpapp/stump/issues/92)) [[0e79aec](https://github.com/stumpapp/stump/commit/0e79aec211a1606d90b676cc0f8ce1ceeda863d7)]
-  feat: utoipa for openapi/swagger ([#91](https://github.com/stumpapp/stump/issues/91)) [[87fc414](https://github.com/stumpapp/stump/commit/87fc414e56520ed63dc8070884e8a0ff9e20aa95)]
-  chore(misc): lots of small changes, package updates ([#90](https://github.com/stumpapp/stump/issues/90)) [[60b18d8](https://github.com/stumpapp/stump/commit/60b18d8111466f6554dbe570a36aea7123262037)]
-  chore(docker): allow downgrade to regular user via environment variables ([#89](https://github.com/stumpapp/stump/issues/89)) [[da20577](https://github.com/stumpapp/stump/commit/da2057773c45fb06c96cbe9101f63e23c9a509b7)]
-  fix desktop sse connected status [[e50dd04](https://github.com/stumpapp/stump/commit/e50dd04ddadc5a8290650a354edb1d26ce62eb30)]
-  fix: cookie not being set causing infinite loop + count query ([#88](https://github.com/stumpapp/stump/issues/88)) [[c3fe603](https://github.com/stumpapp/stump/commit/c3fe603647157f167ed970734f2e7aad267a58f0)]
-  chore: various repo improvements and optimizations ([#87](https://github.com/stumpapp/stump/issues/87)) [[5e1e762](https://github.com/stumpapp/stump/commit/5e1e762ec16b34a81c471a2531fb6cb177296fb8)]
-  chore: add nix dev environment ([#86](https://github.com/stumpapp/stump/issues/86)) [[f8e3dfc](https://github.com/stumpapp/stump/commit/f8e3dfcd152c2c8ed7bd86cdf0320eaa6b810dd9)]
-  Update README.md [[840fa9a](https://github.com/stumpapp/stump/commit/840fa9a782affdaac4690642e24716da6b486f3c)]
-  very basic homepage ([#85](https://github.com/stumpapp/stump/issues/85)) [[087d171](https://github.com/stumpapp/stump/commit/087d1712bc1846a4aca06815e50fa8ba05ef351a)]
-  tweak ci and fmt [[78ac1cc](https://github.com/stumpapp/stump/commit/78ac1cc07d7f9bae6c5d6f8db25ffb6adc6fa3cf)]
-  Nightly build for web, desktop and server ([#83](https://github.com/stumpapp/stump/issues/83)) [[181e782](https://github.com/stumpapp/stump/commit/181e7828d28ed188351012e219699cdb23dd0df7)]
-  user api functions ([#81](https://github.com/stumpapp/stump/issues/81)) [[d403fdb](https://github.com/stumpapp/stump/commit/d403fdb55c0c24bdba31523c807ecab9748bd0dd)]
-  misc dx + bring in ci ([#80](https://github.com/stumpapp/stump/issues/80)) [[da3fe1b](https://github.com/stumpapp/stump/commit/da3fe1bed414f94d8de7608d5d9d1640975a9141)]
-  super basic job history table ([#77](https://github.com/stumpapp/stump/issues/77)) [[54bd467](https://github.com/stumpapp/stump/commit/54bd46700e50d54375bd263ed0cf9fdd5fb17e82)]
-  Develop ([#76](https://github.com/stumpapp/stump/issues/76)) [[f789eef](https://github.com/stumpapp/stump/commit/f789eef0753bfe7333b27e4b219ec5dfbf95c9c6)]
-  Added SystemD Service File ([#75](https://github.com/stumpapp/stump/issues/75)) [[ff21242](https://github.com/stumpapp/stump/commit/ff2124266d40db1aca42027942aad5e3c15dc1f7)]
-  log middleware started [[a34c1f5](https://github.com/stumpapp/stump/commit/a34c1f5e5a4aca7b0048223bd6ae380ae119c460)]
-  Job cancelling ([#73](https://github.com/stumpapp/stump/issues/73)) [[b58bdfd](https://github.com/stumpapp/stump/commit/b58bdfd34fe4489d15bb934c369c7de9302772c6)]
-  fix prisma.rs in docker, more verbose version api, misc tweaks [[2e92cb5](https://github.com/stumpapp/stump/commit/2e92cb505be462c27730cfd284aeb4395ed67adf)]
- 🤮  [[5d06b89](https://github.com/stumpapp/stump/commit/5d06b89016bcc1eb880182599dc9e6104dfa47ec)]
-  misc fixes [[78bfbeb](https://github.com/stumpapp/stump/commit/78bfbeb8a97f769328ca1bda2a797971db5de760)]
-  add test [[51199d6](https://github.com/stumpapp/stump/commit/51199d64ea2f104fc1b8f85d403df44c50d24f20)]
-  fix opds page streaming [[a08d692](https://github.com/stumpapp/stump/commit/a08d69241a0404c1e3127da4eea1364a8451347f)]
-  functional tests [[a430659](https://github.com/stumpapp/stump/commit/a4306596cc646623eec3bee0ecc1c57df4575f6b)]
-  moved docs [[e79dfc8](https://github.com/stumpapp/stump/commit/e79dfc8ae0a27f82eca288a59f5fbd65e1635fe0)]
- 😩 🙏 [[f19e376](https://github.com/stumpapp/stump/commit/f19e37693211b7da0dd374a8d319713cd92f5c74)]
-  misc [[29e84e8](https://github.com/stumpapp/stump/commit/29e84e8589b107101a90a5991e73fc29c5155fec)]
- 🙏  [[9e5779c](https://github.com/stumpapp/stump/commit/9e5779c329e3b41162bb5172987afface0597061)]
-  clippy upkeep [[3c52378](https://github.com/stumpapp/stump/commit/3c52378cb15c1ddeba4f963013f0c6315fc4e145)]
-  fix baseUrl in release profile [[db7630a](https://github.com/stumpapp/stump/commit/db7630afc2ad72d9a2bba5a1fc9a1d03d24b41e9)]
-  hrm [[8394bd8](https://github.com/stumpapp/stump/commit/8394bd8ff9eafd5e334eaea009cd09ff2c4048d7)]
-  oops [[2a06386](https://github.com/stumpapp/stump/commit/2a0638600e44525215e8a726103e619ac219257e)]
-  lmao oops [[365be15](https://github.com/stumpapp/stump/commit/365be151cb2639ed63d1316769ff69eea6708235)]
-  rust docs, small axum fixes [[167755f](https://github.com/stumpapp/stump/commit/167755f3c561ea247320b8c6cb82d9a0ef3b1f5e)]
- 🚀  [[964867a](https://github.com/stumpapp/stump/commit/964867aa99aaa3d366e4c95b04509255b96ec4f2)]
-  almost done [[647d242](https://github.com/stumpapp/stump/commit/647d2425ad412fb4fe463b0f3bc3bf8afff03eb9)]
-  websockets [[e5e7030](https://github.com/stumpapp/stump/commit/e5e7030eaf64a9bd967af637eff451ddfb9ed7a4)]
-  misc fixes [[efefa49](https://github.com/stumpapp/stump/commit/efefa496c0c54a07572c6303fcea35dc81e60c47)]
- 🚀  [[8eb2352](https://github.com/stumpapp/stump/commit/8eb235215e85898ffaa813396a45c5d5181ae69a)]
-  log, series, tag, user routers [[8f04a36](https://github.com/stumpapp/stump/commit/8f04a362537db633de049fb7c6e9895ffe2c66df)]
-  job, filesystem, sse-&gt;websockets [[4a1aed5](https://github.com/stumpapp/stump/commit/4a1aed505530c6207d02ac758e76f66d08616ba7)]
-  most of media router, epub [[75596f8](https://github.com/stumpapp/stump/commit/75596f89530e720d012f6e72d21a032e0b53aa22)]
-  tracing, opds, environment [[6040dcd](https://github.com/stumpapp/stump/commit/6040dcd5a75c08fca858318f58413a67e1e379b2)]
-  library router [[315cf08](https://github.com/stumpapp/stump/commit/315cf08444c80949bb02fa903a8594fee415666f)]
- 🤧  [[749604e](https://github.com/stumpapp/stump/commit/749604ee553a4bd2b387810cb508729336d387de)]
-  axum is nice, but also not nice [[a76a34b](https://github.com/stumpapp/stump/commit/a76a34b0e427042c293dd8d3010f3cc894333408)]
-  why is this so hard? [[54f0588](https://github.com/stumpapp/stump/commit/54f0588e18bd78a342b23e14daaa9fcdfb7ce89b)]
-  WIP: tests [[c689ed2](https://github.com/stumpapp/stump/commit/c689ed28f7691165e6c3b99c8a4d0ebdf904233a)]
-  move ts to client [[8547768](https://github.com/stumpapp/stump/commit/8547768b952768bb8f264ca6a8d9a577ec47101c)]
-  docs+misc [[ca276d0](https://github.com/stumpapp/stump/commit/ca276d0188bf67d6eeda2ee7d11bcbf1f5fd9484)]
-  tiny debug session [[441b074](https://github.com/stumpapp/stump/commit/441b07423a89b1cdaafdb67c911c4aaabccdca7d)]
-  move integration tests to own crate [[6fbfce3](https://github.com/stumpapp/stump/commit/6fbfce3f71c93dbb01f7881a4dded9672a62a8f6)]
-  la la la, a little bit Alexis [[c831982](https://github.com/stumpapp/stump/commit/c8319829f0d18a9dd7937e72e5a5e101db66b076)]
-  just a little misc [[1a9f1fa](https://github.com/stumpapp/stump/commit/1a9f1fab79875b5af08bb907de39673fd5e81fd0)]
-  remove excess, misc [[7b19378](https://github.com/stumpapp/stump/commit/7b193782ebf437bba8f9e7042e8d1a1e2dfa3b5d)]
-  WIP integration tests [[bbc7ba3](https://github.com/stumpapp/stump/commit/bbc7ba3364090de3ac24aa7f575eb5f6dbed565a)]
-  lol or maybe i am [[33fa1b4](https://github.com/stumpapp/stump/commit/33fa1b43084ba5db0ada91a9ef34abe80306be0e)]
-  hey im not totally incompetent [[1dc0a8b](https://github.com/stumpapp/stump/commit/1dc0a8b0f7faafcd5dcbcf4f195b87044c54a3bf)]
- 🤦  [[d2ff2bf](https://github.com/stumpapp/stump/commit/d2ff2bfb09fd070814b5e1529a36c1e886f0f06c)]
- 😭  [[49ed087](https://github.com/stumpapp/stump/commit/49ed087bf7bbe84168ae63e86ae7520fcdbbc2de)]
-  fkdjafkjd;asl [[fdd6b7b](https://github.com/stumpapp/stump/commit/fdd6b7b29d4ed4c2c4ec98a6c662821ffe450b10)]
-  cringe [[03506ac](https://github.com/stumpapp/stump/commit/03506ac6608c8eac1fde65e6c167357091a5bdb2)]
-  kicking screaming crying [[cc96bce](https://github.com/stumpapp/stump/commit/cc96bce58c1debdf1273ace24f6e96684e0af67c)]
-  lots of tweaks, mostly ui [[e34ec0a](https://github.com/stumpapp/stump/commit/e34ec0aba930f8db001eff087d90ba2d0777869c)]
-  small responsiveness tweaks [[7034a8b](https://github.com/stumpapp/stump/commit/7034a8bc068be82f98451b1827187f646a37e520)]
-  [#43](https://github.com/stumpapp/stump/issues/43) library patterns + misc [[26b9d0e](https://github.com/stumpapp/stump/commit/26b9d0edbea0b5272b5355880b4fd613c121ec13)]
-  well, if it isnt the consequences of my own actions [[61867d5](https://github.com/stumpapp/stump/commit/61867d59d487cfec38d24296417b5f9be7e335fb)]
-  updating some docs during lunch [[92f363b](https://github.com/stumpapp/stump/commit/92f363b8777870c4b10c206bd63465b46f3c2e2a)]
-  more messing around [[3634e5d](https://github.com/stumpapp/stump/commit/3634e5dd68cb5972cbeeb5f7b039a72486abbe55)]
-  messing around 🤷‍♂️ [[e441663](https://github.com/stumpapp/stump/commit/e4416639b453cdeae54fcafb43f44d1fefbf1e63)]
-  query ordering direction from UI [[2968520](https://github.com/stumpapp/stump/commit/296852031d4e6282d6fc46ab2b22bd67cae1210b)]
-  command palette mock [[8fe31d6](https://github.com/stumpapp/stump/commit/8fe31d6c14d0086b1f139518ede9142c1882eb8d)]
-  extract baseUrl form, created server connection error page [[d67fa81](https://github.com/stumpapp/stump/commit/d67fa817f8cc7b5ee05744724047b47c4566aa80)]
-  Merge pull request [#47](https://github.com/stumpapp/stump/issues/47) from aaronleopold/reorg-experiment-smaller [[131ef51](https://github.com/stumpapp/stump/commit/131ef51d3fd99a6e0d04cbe993fc77a3867d5d6e)]
-  docker still works, small fix [[32aff71](https://github.com/stumpapp/stump/commit/32aff7102e5a2fab935317330336e2bffc5bf0a8)]
-  fix [#39](https://github.com/stumpapp/stump/issues/39) scan issue [[98eb59e](https://github.com/stumpapp/stump/commit/98eb59e79d693b0aa20fca92e4217203f0e9f417)]
-  Merge branch &#x27;develop&#x27; into reorg-experiment-smaller [[007dfb4](https://github.com/stumpapp/stump/commit/007dfb455a1efd254b233008977e5492df8b1227)]
-  bump [[407cb79](https://github.com/stumpapp/stump/commit/407cb795ed46d7b13449ab76f94cf6a6bb2c0c8d)]
-  adjustments, onboarding page [[aaf34a4](https://github.com/stumpapp/stump/commit/aaf34a417f4661bdf06c52b93c92a9e73e5b8787)]
- 🥲  [[879d132](https://github.com/stumpapp/stump/commit/879d13258d1e927546eac889c957f022e9ff1158)]
- 🥲  [[f512c55](https://github.com/stumpapp/stump/commit/f512c55215e7711891fff2c22e8d4ddd88f19ce1)]
- 🥲  [[ee199fa](https://github.com/stumpapp/stump/commit/ee199fa17e29f52fca5f5b1a5aeecd93f533d09e)]
-  literally never ending [[2800f48](https://github.com/stumpapp/stump/commit/2800f486540c9bf48184e29ff47e807fe755d6c3)]
-  kicking screaming crying pooping peeing [[cb8a631](https://github.com/stumpapp/stump/commit/cb8a631a52aeeea12c4b2cdae73727e2b02495f7)]
-  step by step [[a0d0fcc](https://github.com/stumpapp/stump/commit/a0d0fccd5f2c700b2b7f013be032f6a65b2d277a)]
-  brick by brick [[2690933](https://github.com/stumpapp/stump/commit/2690933a0ade9cb101c1e76d4b85acbe12c7ee5d)]
-  working on reorg [[25bdcb6](https://github.com/stumpapp/stump/commit/25bdcb6fb643f406fc36043b057437d8d829af10)]
-  logical rename [[c5dd00b](https://github.com/stumpapp/stump/commit/c5dd00bc7c326f21627b1d52cc517dcaf46fb0a3)]
-  update readme [[6081081](https://github.com/stumpapp/stump/commit/60810819f0bcfbddbbba76070c4c5be728992a9e)]
-  Merge pull request [#32](https://github.com/stumpapp/stump/issues/32) from aaronleopold/develop [[2158372](https://github.com/stumpapp/stump/commit/2158372345777ade4b3243cad54c493ef652cf99)]
-  icons [[5727b4f](https://github.com/stumpapp/stump/commit/5727b4f82f941380923aa1b456cbeba6d7578991)]
-  basic workspaces added [[e96971e](https://github.com/stumpapp/stump/commit/e96971e9970c237f99e17cb74fc361b0dccdf616)]
-  fix devtools showing in docker [[3c7a0d7](https://github.com/stumpapp/stump/commit/3c7a0d7bd89c5efe792ff63a8a3156073c8afdb6)]
-  bump prisma [[0450ce3](https://github.com/stumpapp/stump/commit/0450ce3f0b7579d7565050f71a73c4f24d4da40b)]
-  lmao im so silly oops [[ae79f65](https://github.com/stumpapp/stump/commit/ae79f65912c8b51d1c3743f3589a721ddde9fe3f)]
-  cleanup, misc [[6fd19e9](https://github.com/stumpapp/stump/commit/6fd19e9bda35b07c3e3a8f0c9167378867be60d1)]
-  detect missing series, misc clean up [[125c20d](https://github.com/stumpapp/stump/commit/125c20dc10df3a013da232b217b4ebadfbd3d4ff)]
-  clean up [[de98ff5](https://github.com/stumpapp/stump/commit/de98ff5c73a602eee8fb6c312472e38270a59d5f)]
-  should i go outside? [[6b3c5ce](https://github.com/stumpapp/stump/commit/6b3c5ceb5dc0247e0480514675aa9b539d8acf8a)]
-  screaming crying throwing up [[4f41e03](https://github.com/stumpapp/stump/commit/4f41e03804f33966f4183f8879a6495f8bc66b0e)]
-  update/create library with options, scan passes lib options [[f70591d](https://github.com/stumpapp/stump/commit/f70591dcda90b307de55eb290a99827f1bc4639f)]
-  WIP: library options [[059fdf1](https://github.com/stumpapp/stump/commit/059fdf10100382850e9d664897d00c8292472f07)]
-  Merge pull request [#31](https://github.com/stumpapp/stump/issues/31) from aaronleopold/aleopold--rs-codegen [[dc05c59](https://github.com/stumpapp/stump/commit/dc05c59b2cf9e0ec7dd14212712d15bd6383c598)]
-  rust -&gt; typescript codegen [[2253160](https://github.com/stumpapp/stump/commit/22531606099e1f5b650320c0a420fb2b6637fddb)]
-  fix breaking pcr changes [[d48740a](https://github.com/stumpapp/stump/commit/d48740aa1c7e09ca346dd89a377c471d2a171bd3)]
-  bug fix, worked on toolbar [[7613285](https://github.com/stumpapp/stump/commit/7613285fe6bff55ed64653479d1b6ea80dca85ab)]
-  opt, reorg, mocking some UI stuff [[8508041](https://github.com/stumpapp/stump/commit/85080411128d54e94cb3939539a8caea04947c64)]
-  Merge branch &#x27;develop&#x27; of https://github.com/aaronleopold/stump into develop [[c9d2376](https://github.com/stumpapp/stump/commit/c9d237699486d9a81cb0d7c6c60d80afc9ba3b36)]
-  small ui changes [[b331dd2](https://github.com/stumpapp/stump/commit/b331dd29dd894c12c1558d32727d59950a10862a)]
-  bump prisma [[1d3af0d](https://github.com/stumpapp/stump/commit/1d3af0dbb10604a98577598a685d559a58dbe7f8)]
-  image reader rework wip (kinda), other misc [[533ef97](https://github.com/stumpapp/stump/commit/533ef9788aba711c61a04b69bd0ff041ea78f4c8)]
- 🤷  [[5086c33](https://github.com/stumpapp/stump/commit/5086c3300acbe5a67fcd069ff2ccd0b68368e948)]
-  wip: convert on scan and other misc [[d417359](https://github.com/stumpapp/stump/commit/d417359df52712a4854441f53e9a03fa70cdbe20)]
-  rough impl for rar-to-zip conversion [[ee2d3c3](https://github.com/stumpapp/stump/commit/ee2d3c3a70e8c19c04e2c75bc6e2c16fb5e232e9)]
-  sorry rars [[3d228cd](https://github.com/stumpapp/stump/commit/3d228cdcfba07521f0406c3ae80d152079ef5267)]
-  Merge branch &#x27;develop&#x27; of https://github.com/aaronleopold/stump into develop [[70220a4](https://github.com/stumpapp/stump/commit/70220a494214a8bf2c547b0ed700aa2effefc584)]
-  save my spot before I change a lot [[aa15bb2](https://github.com/stumpapp/stump/commit/aa15bb2e87a5a0c83a6ab08b3ed298f743606711)]
-  Merge remote-tracking branch &#x27;origin/main&#x27; into develop [[debb11a](https://github.com/stumpapp/stump/commit/debb11a8a9a42849109a2a6f9754d9f6e71349dd)]
-  Merge pull request [#30](https://github.com/stumpapp/stump/issues/30) from aaronleopold/aleopold--job-overhaul [[ea9fa42](https://github.com/stumpapp/stump/commit/ea9fa421030d638d2931953855f0edd868ab7802)]
-  debug [[a27030b](https://github.com/stumpapp/stump/commit/a27030b7b1fd52bcf79ffe658224a1a39c2c0c52)]
-  Merge branch &#x27;aleopold--job-overhaul&#x27; of https://github.com/aaronleopold/stump into aleopold--job-overhaul [[de9504b](https://github.com/stumpapp/stump/commit/de9504b1eb7fda76a2ee1b3e6c9d8da28da7bc13)]
-  tweaks, added types [[d485107](https://github.com/stumpapp/stump/commit/d48510791f0a9c782f6407b1a620daf58d4df819)]
-  jobs migration [[470524e](https://github.com/stumpapp/stump/commit/470524efdc645a5d19403e4768b6f4d888966cda)]
-  is it finally over? [[9429021](https://github.com/stumpapp/stump/commit/94290215af642e9b7f08ea91146fe1f739e38e7c)]
-  messy messy messy [[03fd68a](https://github.com/stumpapp/stump/commit/03fd68ab1937aaf39294adfaa25e9869bc103b2e)]
-  error fallback design [[9adf7c7](https://github.com/stumpapp/stump/commit/9adf7c7e2b63ff730bf06a7c896bde1feeb152cb)]
-  more jobs work [[ad2a253](https://github.com/stumpapp/stump/commit/ad2a253fa9dfda6a82b29cf6328c60b3e8571234)]
-  painful [[ff004ba](https://github.com/stumpapp/stump/commit/ff004bac2e40b9e5a32c593d9bff5967827df235)]
-  oops [[c3c9ef7](https://github.com/stumpapp/stump/commit/c3c9ef78aae69fc81adfa4c21052ffc8997497d7)]
-  job persisting [[5229b6d](https://github.com/stumpapp/stump/commit/5229b6d86858b910523d2a82ce73f7746ff814d3)]
-  bah humbug [[b90f4b5](https://github.com/stumpapp/stump/commit/b90f4b5a298ec987f768272c0d8c82ad5c5abe26)]
-  jobz [[2767568](https://github.com/stumpapp/stump/commit/27675688b47882c78a32229b662c63507920f044)]
-  Update CONTRIBUTING.md [[9f86aee](https://github.com/stumpapp/stump/commit/9f86aeecd5af8dde0cef6f5036f11f046fb043ad)]
-  fun [[a8b068f](https://github.com/stumpapp/stump/commit/a8b068f04acac0065e446c292fa3d04e7862a005)]
-  wip jobs [[1a4dc55](https://github.com/stumpapp/stump/commit/1a4dc55ec50b451b2ef2c41ab0ccc3c019fe64b1)]
-  tweak styles of pagination [[f1badf6](https://github.com/stumpapp/stump/commit/f1badf6f22aab205d773d289630a78eb1cc10bb8)]
-  potential docker permissions fix [[3ce297a](https://github.com/stumpapp/stump/commit/3ce297a6fc0809bbf4d4410d985b16f54378b732)]
-  Decrease zustand usage ([#28](https://github.com/stumpapp/stump/issues/28)) [[f309c15](https://github.com/stumpapp/stump/commit/f309c157ec59949d2db38cd88c8f9de98a5a4bf1)]
-  v4 react-query, fixed libraries stats query [[5ddaebf](https://github.com/stumpapp/stump/commit/5ddaebfe239352caac83e7b07138427bf426d747)]
-  move ui outside components, fix checksum calc [[b2cf5a9](https://github.com/stumpapp/stump/commit/b2cf5a99fea057c4e372c710c12426c64f3a2b29)]
-  move files_to_process calc to scan precheck [[871ba5e](https://github.com/stumpapp/stump/commit/871ba5e99b0ea95e5b1ee4809360c6d21fb85fb7)]
-  simple animated display for stats [[62885f7](https://github.com/stumpapp/stump/commit/62885f793cd314b1030368f036fca197c9e18f15)]
-  basic library stats, reorg client api folder, update some deps, other misc [[6e9e003](https://github.com/stumpapp/stump/commit/6e9e0035771324223e7d28568b2def1032a22b44)]
-  little progress on preferences [[e5951ca](https://github.com/stumpapp/stump/commit/e5951cacdddb6abdcc6e2cd91f8afaefbaa76374)]
-  ugh [[c888e32](https://github.com/stumpapp/stump/commit/c888e329aa8ecb9a313802b735df1da491cf3175)]
-  oops [[16a5f72](https://github.com/stumpapp/stump/commit/16a5f72792f5d3bec5230500dcf9416e1ed1a6a7)]
- 😡  [[7600f1f](https://github.com/stumpapp/stump/commit/7600f1ff97e25da80d679c0120d9cd566591fb46)]
-  dockerfile update, small misc [[f1e61cc](https://github.com/stumpapp/stump/commit/f1e61cca128e67cf9d6d9284a175bfc5e88a3e44)]
-  more OPDS optimizations [[c57770f](https://github.com/stumpapp/stump/commit/c57770fc02bef39752fe82521a41e5239f803a4b)]
-  Merge branch &#x27;aleopold--vite3&#x27; into develop [[d122364](https://github.com/stumpapp/stump/commit/d122364eeb17aba68367164cf4e7b00e61e4154b)]
-  updated everything, seems okay [[6b88ac5](https://github.com/stumpapp/stump/commit/6b88ac5245cbfc3d8b812d83f41ef0d5559f110d)]
-  giving OPDS some love again, optimizing queries [[79caee3](https://github.com/stumpapp/stump/commit/79caee366c58ca3aee9a71b08a5d85e68a07757e)]
-  oopsie fixed website preview image + misc [[76479db](https://github.com/stumpapp/stump/commit/76479dbf71eca8651538e6d5034c74a50392d96d)]
-  fix vercel [[f00cf00](https://github.com/stumpapp/stump/commit/f00cf004adf45fb2d476dafe359bb03e66cdb4c7)]
-  Merge pull request [#26](https://github.com/stumpapp/stump/issues/26) from aaronleopold/develop [[1af51ae](https://github.com/stumpapp/stump/commit/1af51aed037bee502c792a20d31a1e6667979949)]
-  mostly readme updates [[d5e23cc](https://github.com/stumpapp/stump/commit/d5e23cc20d04d3713dee9b05fa7adcf0617cd57a)]
-  move types to core, wip locale persisting [[adea9ca](https://github.com/stumpapp/stump/commit/adea9ca03b84644847dc09ace3cc6016a9675399)]
-  starting ui for general settings, its just OK ig [[dde7578](https://github.com/stumpapp/stump/commit/dde7578f77b64ff936d4a3bb52ee44c77eb85774)]
-  small tweaks [[0e88ef4](https://github.com/stumpapp/stump/commit/0e88ef4fa58fc455f338efc21dea66b6df75993a)]
-  oops didn&#x27;t push [[211d16b](https://github.com/stumpapp/stump/commit/211d16bfdac885e52bd81ea563b73296a23f2ac1)]
-  made readme cute [[bbcbd74](https://github.com/stumpapp/stump/commit/bbcbd7456c72a2274759ba334cf2587d37365f71)]
-  Scanner rework ([#25](https://github.com/stumpapp/stump/issues/25)) [[f2b06d6](https://github.com/stumpapp/stump/commit/f2b06d68991396975d6cf1ee8a324619f5d0e535)]
-  ran fmt, added doody query &gt;:( [[1f09af9](https://github.com/stumpapp/stump/commit/1f09af9f98183dcd3696bb481447126e1d2aa833)]
-  started i18n, tweak website [[52a25d5](https://github.com/stumpapp/stump/commit/52a25d5f761fe6778709b3f6aa90375c07d2e2d1)]
-  WIP: optimizing paginated queries [[bf932d5](https://github.com/stumpapp/stump/commit/bf932d5809aeca364871141278a6bb210485ba6c)]
-  WIP: drafting traits for optimized paginated queries [[353f190](https://github.com/stumpapp/stump/commit/353f190fac8f183dbee9def356c6e92d91518d11)]
-  WIP: drafting query optimizations [[9092be3](https://github.com/stumpapp/stump/commit/9092be3b9688199bba7853e85162586db4b65a4f)]
-  arm64 docker image now works [[530d706](https://github.com/stumpapp/stump/commit/530d706512f7d80dcba3eb20e34a02486677b741)]
-  running out of ideas to get docker working on arm &gt;:( [[3795375](https://github.com/stumpapp/stump/commit/3795375ded999dab9e10b2aa8ef63d612339cc2e)]
-  continue reading button [[611d7e0](https://github.com/stumpapp/stump/commit/611d7e0b331325632bc1521eeeec213125b43659)]
-  added up next in series endpoint [[dc9dbc1](https://github.com/stumpapp/stump/commit/dc9dbc19b396768d204fd48de8ad5f2964093d7f)]
-  Merge pull request [#24](https://github.com/stumpapp/stump/issues/24) from aaronleopold/develop [[e402b60](https://github.com/stumpapp/stump/commit/e402b60e1ef82056bdc6fc76300b2a3645f76715)]
-  docker tweaks before flight [[0fe2dcf](https://github.com/stumpapp/stump/commit/0fe2dcf6f014d54e0767a7cdf68b4568a665b6de)]
-  codin on a plane [[a932d6e](https://github.com/stumpapp/stump/commit/a932d6e3bb451082d6452e1d1c1a00d01fd06890)]
-  update branch [[54d3b0f](https://github.com/stumpapp/stump/commit/54d3b0f3c7a0db4d5abf5826c47a7ab826a355c1)]
-  Enable cross compilation (Docker) to aarch64-unknown-linux-musl ([#23](https://github.com/stumpapp/stump/issues/23)) [[e64b754](https://github.com/stumpapp/stump/commit/e64b7540a6e091c2938137dc416e011d67f71cdd)]
-  misc improvements [[0c0f57e](https://github.com/stumpapp/stump/commit/0c0f57e008e65523246ee764def274c90e88b126)]
-  UI uses paginated routes ([#22](https://github.com/stumpapp/stump/issues/22)) [[4219716](https://github.com/stumpapp/stump/commit/421971618a6558121d078336f6845245cafe93a0)]
-  i will get this animation if it kills me [[800d1e8](https://github.com/stumpapp/stump/commit/800d1e80dcec4d4164156d55e7269900b5028d04)]
-  tiny ui tweaks [[a48eb29](https://github.com/stumpapp/stump/commit/a48eb29cdc49e4aaf97250e3a073333841859a87)]
-  repo restructured ([#20](https://github.com/stumpapp/stump/issues/20)) [[2b98498](https://github.com/stumpapp/stump/commit/2b98498873d343077d20944f4e17f2f3c6c43c3c)]
-  agh [[b9b35e2](https://github.com/stumpapp/stump/commit/b9b35e24c396f9c6d49eb115e1413d5b5a34c382)]
-  misc ui improvements [[157327f](https://github.com/stumpapp/stump/commit/157327f09aab93da817dc8421da38faedf76f4ee)]
-  fixed annoying mobile viewport issue [[a938d63](https://github.com/stumpapp/stump/commit/a938d632946d0dedbd6083211730491f90960384)]
-  tiny tweaks [[9af9386](https://github.com/stumpapp/stump/commit/9af9386daa920a58e8ffbaad1650af89d8f574f7)]
-  chugging away :sobs: [[d319db1](https://github.com/stumpapp/stump/commit/d319db1bb8bd7bbb796f2c8c30dbf7dfad31fdd4)]
- 😩  [[99f90d0](https://github.com/stumpapp/stump/commit/99f90d0d011ad7b70387418beda54d202ce6cd3e)]
-  swipe for lazy epub reader [[db68e3c](https://github.com/stumpapp/stump/commit/db68e3c888cfa360c3890f90d94750e9cf17d566)]
-  tiny work [[87e1f9d](https://github.com/stumpapp/stump/commit/87e1f9d2df07b17610ffc44f447c417663b14232)]
-  just a little epub progress [[6e90c92](https://github.com/stumpapp/stump/commit/6e90c9234b11f07c2b424762cc79e5cb9475345d)]
-  epubs will kill me [[bec98b7](https://github.com/stumpapp/stump/commit/bec98b72301cbacf0d479f881ca83f9083187036)]
-  agh [[62fa554](https://github.com/stumpapp/stump/commit/62fa554106229e8f2bc86ce79633e045039b74b0)]
-  WIP: gonna be so tedious lol [[5e535af](https://github.com/stumpapp/stump/commit/5e535af39da9e156f6fb6b195f56fbad5b72a6fc)]
-  WIP: super hacky, working on epub client side [[113d7d8](https://github.com/stumpapp/stump/commit/113d7d8e369f49d53cc8a642170975b6ed4065c0)]
-  baby tests [[1ff1161](https://github.com/stumpapp/stump/commit/1ff11615fe547340ad6209bbdf553e835da98892)]
-  WIP: epub backend models, epub api routes [[dbbd4c2](https://github.com/stumpapp/stump/commit/dbbd4c20b4c3eda7721363a271a698fbb9464559)]
-  tiny things [[7a10c55](https://github.com/stumpapp/stump/commit/7a10c55ecd6a54d9d3ad1059c94429f957a99817)]
-  webp mime temp quick fix [[1c09310](https://github.com/stumpapp/stump/commit/1c09310f57a2d79476492886d96895bf11bf90d4)]
-  houston we have terrible but functional epub rendering [[0114a37](https://github.com/stumpapp/stump/commit/0114a372e785f2b5f00f5573b923b4680c5a2c3f)]
-  janky epub thumbnail [[cb58796](https://github.com/stumpapp/stump/commit/cb58796706704c01800515a8b1e502b28ec72caa)]
-  epub checksum [[29fb576](https://github.com/stumpapp/stump/commit/29fb57648e3ce49b65d5ac0e24dccf68da649899)]
-  saving progress, making feature branch [[fcebc5a](https://github.com/stumpapp/stump/commit/fcebc5ab19359757b97f977f80321803984fa6e8)]
-  WIP: toml env config, needs more testing but seems okay [[d0e4d62](https://github.com/stumpapp/stump/commit/d0e4d62bdebdc7b9f0d9e247c531ac2afd3356d9)]
-  custom env configuration via toml [[857cf2c](https://github.com/stumpapp/stump/commit/857cf2cc4e9220654764879da60674df55531dda)]
-  directory picker [[b434f96](https://github.com/stumpapp/stump/commit/b434f961da4d4930e56cd359889c13d934f9622c)]
-  meh live notification reconnect [[0065928](https://github.com/stumpapp/stump/commit/0065928aec696fb0b285dc4f2262e650014463d4)]
-  added directory listing api, cleaned some warnings [[4878319](https://github.com/stumpapp/stump/commit/487831937d8197e8e2f40107c063075fa35ec918)]
-  little tweaks, put logging back [[4aa929c](https://github.com/stumpapp/stump/commit/4aa929c6d764d7a556433a215f500e926a2749fb)]
-  started user api [[9bfc412](https://github.com/stumpapp/stump/commit/9bfc4120aa310dca329f3996596304adeca77d64)]
-  basic duplicate detection (via api) [[88aac54](https://github.com/stumpapp/stump/commit/88aac54d5ad2b9b38e51eaa508ff80d7ce96fd49)]
- 😬  [[b29a6fe](https://github.com/stumpapp/stump/commit/b29a6fec52b24b95934034744f6bf54ac4c9f128)]
-  maturity lol [[81dfaf7](https://github.com/stumpapp/stump/commit/81dfaf76f54ad4e5e382e12d1a370aa6ac5a4e50)]
-  Develop changes ([#18](https://github.com/stumpapp/stump/issues/18)) [[892064e](https://github.com/stumpapp/stump/commit/892064e3062d03526893073841843a8bd2948c5c)]
-  Develop changes ([#15](https://github.com/stumpapp/stump/issues/15)) [[3e345c0](https://github.com/stumpapp/stump/commit/3e345c0b815c128b9f9f2318cf169a80e4f04bde)]
-  revert vercel config for now [[da95f2a](https://github.com/stumpapp/stump/commit/da95f2a303370446937c169f1941a9f237571c21)]
-  Develop changes ([#14](https://github.com/stumpapp/stump/issues/14)) [[a67606f](https://github.com/stumpapp/stump/commit/a67606f58e82ceadb924a94098ba8cea21389cad)]
-  Develop changes ([#13](https://github.com/stumpapp/stump/issues/13)) [[48eff04](https://github.com/stumpapp/stump/commit/48eff04e6597de2e5d5d2bf1ef90ab9687bddc68)]
-  Develop changes ([#12](https://github.com/stumpapp/stump/issues/12)) [[f857849](https://github.com/stumpapp/stump/commit/f857849900cae6131adfab52557a8369384541a1)]
-  oops [[8f195da](https://github.com/stumpapp/stump/commit/8f195da5b937ffd190924c45e3d356ef67d78e8f)]
-  fix workspace issues [[bec696d](https://github.com/stumpapp/stump/commit/bec696d7c4b10eb8aaf3b0c241f0623949f25548)]
-  Squashed commit of the following: [[d1add96](https://github.com/stumpapp/stump/commit/d1add96ade0bcfa05c51a71cfc8f880365293ed0)]
-  merge develop to main ([#11](https://github.com/stumpapp/stump/issues/11)) [[0990f70](https://github.com/stumpapp/stump/commit/0990f709b59b03bb2982c38ddc2dd79ad9a685ff)]
-  Create CODE_OF_CONDUCT.md [[1a10769](https://github.com/stumpapp/stump/commit/1a10769faa2293fb59588253a94099c8d125e8da)]
-  Merge develop into main [[5e972a0](https://github.com/stumpapp/stump/commit/5e972a0ccb8e638cedfc3563266177f488945045)]
-  Merge branch &#x27;main&#x27; of https://github.com/aaronleopold/stump [[01056ab](https://github.com/stumpapp/stump/commit/01056abc6cc1a3124f50adc91350ba0b1041823d)]
-  quick fix oop [[5028178](https://github.com/stumpapp/stump/commit/50281783ecd86efc06bc0adc1b618a4a195507c5)]
-  Develop changes ([#9](https://github.com/stumpapp/stump/issues/9)) [[079d139](https://github.com/stumpapp/stump/commit/079d139ac6e9d225ad29ea34dc4539255bff6160)]
-  Migrate from SeaORM to Prisma ([#8](https://github.com/stumpapp/stump/issues/8)) [[96472f6](https://github.com/stumpapp/stump/commit/96472f6de6ca29fb9d75694562c6d0770cd75125)]
-  tiny progress [[26e0bb8](https://github.com/stumpapp/stump/commit/26e0bb8476512103fa2e6669e456d2c30f179ef1)]
-  Kinda reworked scanner ([#7](https://github.com/stumpapp/stump/issues/7)) [[150879a](https://github.com/stumpapp/stump/commit/150879a4ccf3c2599175446c5b961934f6b6c837)]
- 😩  [[e12e445](https://github.com/stumpapp/stump/commit/e12e445bc7d10704acaa0fcf93d4528d6f303196)]
-  Merge branch &#x27;develop&#x27; of https://github.com/aaronleopold/stump into develop [[3c39ae4](https://github.com/stumpapp/stump/commit/3c39ae4cef71a285eb3060baa76b3287628bdd17)]
-  werkin it [[3c2b6f9](https://github.com/stumpapp/stump/commit/3c2b6f9e3c053a7de35f680dd48330d9eb281660)]
-  aint much but honest work [[61869d5](https://github.com/stumpapp/stump/commit/61869d5a57d32a312678b7018f654209304c4959)]
-  whoop there it is ([#5](https://github.com/stumpapp/stump/issues/5)) [[e92e086](https://github.com/stumpapp/stump/commit/e92e086783410e781f28750eb2fcf99b4f6cc002)]
-  lol oops messed that up [[a709ef3](https://github.com/stumpapp/stump/commit/a709ef39c1d5e9c2e4b75d686dcb32b95dd1d9dd)]
-  Merge branch &#x27;react&#x27; [[4516ca7](https://github.com/stumpapp/stump/commit/4516ca7d4cf9744a0ac3f704a52acc528050f855)]
-  oof [[027d265](https://github.com/stumpapp/stump/commit/027d26571d9d27d828fa343ecc779531f9677681)]
-  workin [[81b8759](https://github.com/stumpapp/stump/commit/81b8759f06baf32ac99864eaa588344ced09e4b4)]
-  ugh [[f80d08e](https://github.com/stumpapp/stump/commit/f80d08e93ed809e7aeb1cf43bf88e7449a214849)]
-  welp [[f49baed](https://github.com/stumpapp/stump/commit/f49baedeb00336bb7563e15507fa1244beb9b3e4)]
-  auth broke :) [[132d9cd](https://github.com/stumpapp/stump/commit/132d9cde7b4903e9616260c23d8106252ce240e7)]
-  oop [[a2522a0](https://github.com/stumpapp/stump/commit/a2522a007df1978129100692942327fd2c40a2b6)]
-  did tiny stuff [[3a31abb](https://github.com/stumpapp/stump/commit/3a31abb1ca00aac41aa40619e13001d3da4e0228)]
-  little by little [[f844e7f](https://github.com/stumpapp/stump/commit/f844e7ff9e2187b258dc4b18f09b9c58a03b915d)]
-  SeaORM Migration CLI ([#4](https://github.com/stumpapp/stump/issues/4)) [[cd85b5e](https://github.com/stumpapp/stump/commit/cd85b5e96994ad0d6eed12084c0536389942cb5d)]
-  did some stuffs [[f4e4568](https://github.com/stumpapp/stump/commit/f4e4568b83a9f2b4d00dd6201f569bee4828386b)]
-  prettier update [[fb8e1c2](https://github.com/stumpapp/stump/commit/fb8e1c2a4b700850fb5651c7932edd74a2667c37)]
-  wip trying new errors [[70fba7a](https://github.com/stumpapp/stump/commit/70fba7a8d60e96b1f00b0756148a101cbb2961c7)]
-  wip starting to rewrite indexing [[b490c7b](https://github.com/stumpapp/stump/commit/b490c7b86696171eb069b755c851dc497c041c99)]
-  fixed build issues [[1b4f639](https://github.com/stumpapp/stump/commit/1b4f63995b264a9209aa9eb6caa469722b154ce5)]
-  wip connecting frontend to backend [[ce9b08e](https://github.com/stumpapp/stump/commit/ce9b08e502d7fb4269aaf35e525f9c7aa126efc0)]
-  update readme [[160bc5c](https://github.com/stumpapp/stump/commit/160bc5c262d634e7530378e5219b83ee6635e887)]
-  update prettier (amongst other things) [[b51688b](https://github.com/stumpapp/stump/commit/b51688b0cd8dfe2ce1b510a60fa7e8855c508b35)]
-  worked on frontend today [[3bea978](https://github.com/stumpapp/stump/commit/3bea9784f729483bf80d610d1ae2e3384b0ec47f)]
-  did some work today [[a5f3063](https://github.com/stumpapp/stump/commit/a5f3063ff6fb73124b038c8d40faf1888ed3ce01)]
-  gross poc impl for auth, will rewrite [[b6d4210](https://github.com/stumpapp/stump/commit/b6d42101cb37f78565913c7b74452fe285e14d2d)]
-  added log db table, other stuff [[0107c23](https://github.com/stumpapp/stump/commit/0107c233b058d236a1e46beb4312d5ba7086f0af)]
-  fixed paging bug, started epub support [[613003e](https://github.com/stumpapp/stump/commit/613003e80c7362d315fb9e3971b14ad47073a2db)]
-  favicon [[2cab953](https://github.com/stumpapp/stump/commit/2cab95305be2d5d32446cf22f36f1ac46ead3f9e)]
-  impl logging+event streaming, worked on opds feed for libs [[5aaa657](https://github.com/stumpapp/stump/commit/5aaa65771082979494ab5b4d3ee1b529427d866e)]
-  indexing improvements [[8e0fc83](https://github.com/stumpapp/stump/commit/8e0fc83189b49374efda459ade99cb1862464b62)]
-  improved fs indexing, missing logic to add series fk [[d295972](https://github.com/stumpapp/stump/commit/d295972eed85f54f11a11930f460801d759f77a6)]
-  fixed static serving in docker [[d0c3a65](https://github.com/stumpapp/stump/commit/d0c3a659774f7679c00d95afc09171c19cdb12df)]
-  dockerfile for alpine working [[b70eaa1](https://github.com/stumpapp/stump/commit/b70eaa13c0b26eddab40dbf738af0bee51fb308a)]
- 💩 cbr/rar page streaming, update readme [[7949591](https://github.com/stumpapp/stump/commit/79495917c4a3650a6ddbbb4b1dfb57a838c534ca)]
- 💩 , streaming *almost* fully impl [[eb65a4e](https://github.com/stumpapp/stump/commit/eb65a4e3341db181883761521b78e55c6bb9f48b)]
-  using pnpm, added some colors/names to concurrently [[4b9bd25](https://github.com/stumpapp/stump/commit/4b9bd252c70a255f8a0f58693454ca08c3a2ccd5)]
-  more opds work, abstracted some queries to functions [[28b97fd](https://github.com/stumpapp/stump/commit/28b97fd21141a9100a0ce4085b51be8db3c8d25a)]
-  added page navigation [[896bf15](https://github.com/stumpapp/stump/commit/896bf1515acf893a03e7ee186933afeee6d0110a)]
-  implemented series feed, started thumbnail processing [[5c467b9](https://github.com/stumpapp/stump/commit/5c467b92959e160278ac53ecdce3ae1be724a74c)]
-  awful indexing logic lol, tweaked link-&gt;xml code, added opds series xml [[1430396](https://github.com/stumpapp/stump/commit/1430396d5395067822b7816b2282feabe8c119f1)]
-  started cbz/cbr file processing [[9bbe372](https://github.com/stumpapp/stump/commit/9bbe372565d97f7ec9a0ce3967b731626e4d34a5)]
-  working on fs indexing of libraries [[dc1c4d0](https://github.com/stumpapp/stump/commit/dc1c4d09539d9322ae424e92907d0c072ab2590d)]
-  added some library endpoints, renamed web folder to frontend [[401d004](https://github.com/stumpapp/stump/commit/401d004982aeedaa347ca8a703106183d650e3b4)]
-  tiny changes, setting up api structure [[20b16a1](https://github.com/stumpapp/stump/commit/20b16a174de11f679c14ace1a3fa81206c762b24)]
-  configured basic static serving for web ui [[8f0eb4e](https://github.com/stumpapp/stump/commit/8f0eb4e3a8a0d82d192781021c092f49d0d8393d)]
-  separated routing, figuring out scan logic [[37c2023](https://github.com/stumpapp/stump/commit/37c202388162ced04212e4fb12fbb835ed9c76e5)]
-  xml logic, license and readme [[2467237](https://github.com/stumpapp/stump/commit/2467237eb47b5f3f9d18c425b86cd425b5826cac)]
-  first commit [[433201e](https://github.com/stumpapp/stump/commit/433201e32eee63ffa5011066e5783ed612231bba)]


