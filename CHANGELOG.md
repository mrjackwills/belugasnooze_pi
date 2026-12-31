# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.8.1'>v0.8.1</a>
### 2026-12-31

### Chores
+ dependencies updated, [29246b29](https://github.com/mrjackwills/belugasnooze_pi/commit/29246b29afc69c794b6af0a8fb437ccd9353551b), [656df562](https://github.com/mrjackwills/belugasnooze_pi/commit/656df562db5abb58ef7a50382cd735262b1bcba7)
+ GitHub workflow updated, [c10dea94](https://github.com/mrjackwills/belugasnooze_pi/commit/c10dea94b3341712f7b59dd4f4d6dc148efc753c)
+ Rust version bump, [c5df1452](https://github.com/mrjackwills/belugasnooze_pi/commit/c5df145258ac4d2cb93dd819e5b66588f8553634)
+ Dockerfiles updated, [feb38d71](https://github.com/mrjackwills/belugasnooze_pi/commit/feb38d71409be9fafa0dc58aeaeeca1527314dc3)

### Features
+ use crossfire rather than async_channel, [d6fa5032](https://github.com/mrjackwills/belugasnooze_pi/commit/d6fa503233140affbd9845b19e3ed2161f0f52b1)

### Fixes
+ unblock message loop during reconnect, [45795176](https://github.com/mrjackwills/belugasnooze_pi/commit/457951767b4e25bc6e73839fab29f26343b2248a)
+ _typos ignore CHANGELOG.md git commits, [80b70a3f](https://github.com/mrjackwills/belugasnooze_pi/commit/80b70a3fd955236a15fa61ebd6da3981f6792a74)
+ add timeout to get_led_status, [bcb09a20](https://github.com/mrjackwills/belugasnooze_pi/commit/bcb09a204c9ec1aed9f21932040a62756b4d3582)
+ add timeout to ws socket sender, [173c1b7b](https://github.com/mrjackwills/belugasnooze_pi/commit/173c1b7ba88330cacd9c9b2f67d30cfec450d244)
+ app_error typos, [8a31698e](https://github.com/mrjackwills/belugasnooze_pi/commit/8a31698ee76473834f3962b6968b321edb9db64c)
+ Cargo.toml deb metadata, [c9b6f095](https://github.com/mrjackwills/belugasnooze_pi/commit/c9b6f095cc456211c230af05c88b5eed864ac513)
+ change uptime to u64, [aa8b8db9](https://github.com/mrjackwills/belugasnooze_pi/commit/aa8b8db9215178885d010fc116926cb316445464)
+ don't allow empty alarms vec, [610e01f5](https://github.com/mrjackwills/belugasnooze_pi/commit/610e01f530015b94203dbc7a6fcfcdb867f9ec5a)
+ light loop, [9f07e94e](https://github.com/mrjackwills/belugasnooze_pi/commit/9f07e94e55c904efec14e6faabafc99f1c7cb696)
+ order alarms by day, [120c9ddf](https://github.com/mrjackwills/belugasnooze_pi/commit/120c9ddf36e6bc4ec4fb5f446b8dc0d0b4f03a3e)
+ run.sh add GREEN value, [f4c9cc39](https://github.com/mrjackwills/belugasnooze_pi/commit/f4c9cc39e6179e642d41f47369b6cc896423bccf)
+ atomic writes and explicit results, [ea2b5939](https://github.com/mrjackwills/belugasnooze_pi/commit/ea2b5939296146f4c24b9295fbbf169dbcfc1f63)
+ handle token errors, [4d586220](https://github.com/mrjackwills/belugasnooze_pi/commit/4d58622088711e3fe685c839e9809202036926fc)
+ serve timezone list from backend, [5d3d752b](https://github.com/mrjackwills/belugasnooze_pi/commit/5d3d752b6607f802edfb567b0a5047a91b0c149d)
+ resync connect time and timers, [9fb305d5](https://github.com/mrjackwills/belugasnooze_pi/commit/9fb305d5b237eb1bc3e0a784ff1902ba5966fb36)
+ enforce one socket and cancel old tasks, [a169be12](https://github.com/mrjackwills/belugasnooze_pi/commit/a169be12ddc8c7ae2d822d443c3c9275539b5339)
+ order commands, correlate replies, broadcast light state, [9b4cac30](https://github.com/mrjackwills/belugasnooze_pi/commit/9b4cac30341d97d649817a16811ac28b8a6b7fef)

### Refactors
+ dead code removed, [12487079](https://github.com/mrjackwills/belugasnooze_pi/commit/1248707945eaf9c48739cec59de5a0b87759931d)
+ Dockerfile setup, [438fee64](https://github.com/mrjackwills/belugasnooze_pi/commit/438fee642b6dc6d98911d63a2a560f33920c5f9e)
+ ModelTimezone time & day, [8fad49e8](https://github.com/mrjackwills/belugasnooze_pi/commit/8fad49e8e9f3554beadcdfe3a53fe8397af530bb)
+ align alarm fields, [ed21829c](https://github.com/mrjackwills/belugasnooze_pi/commit/ed21829ceda478f40adba39285e55d4db1f1f273)

### Reverts
+ remove statusfile, [4dc27139](https://github.com/mrjackwills/belugasnooze_pi/commit/4dc2713965ca0fd889ac7f604f9bd77e7c874dfd)

### Tests
+ cleanup filename fix, [ba1db46c](https://github.com/mrjackwills/belugasnooze_pi/commit/ba1db46cac082d00f080892bbfa6c2a66317356a)
+ db shm typo, [ff225ac9](https://github.com/mrjackwills/belugasnooze_pi/commit/ff225ac99163fdae68a7df9c6ad7cea47111a47a)
+ fixed wrong malformed json value, [32d9ff2d](https://github.com/mrjackwills/belugasnooze_pi/commit/32d9ff2dd3e179b2e8b32b8cdcbca3e476bef46b)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.8.0'>v0.8.0</a>
### 2026-07-17

### Chores
+ .devcontainer updated, [951b142c](https://github.com/mrjackwills/belugasnooze_pi/commit/951b142cef08384b2472b487a3512c90da9bdbb8)
+ dependencies updated, [1c4bfaaf](https://github.com/mrjackwills/belugasnooze_pi/commit/1c4bfaafef270432a6cc8b3022d845cd8a90461b), [2bff28f4](https://github.com/mrjackwills/belugasnooze_pi/commit/2bff28f4777c931e89e22fa78f728f64abc66cb8)

### Fixes
+ make sure light is off at start, [a7c05371](https://github.com/mrjackwills/belugasnooze_pi/commit/a7c053718850bfd7d81da48c1bfdfb4fe12797be)
+ .devcontainer missing installs, [6b3ff868](https://github.com/mrjackwills/belugasnooze_pi/commit/6b3ff868f548b4ae2e31a38b36fccc69f8d7a085)

### Features
+ StatusFile implementation, [276796fc](https://github.com/mrjackwills/belugasnooze_pi/commit/276796fc38ed6fab53c91290a43393c47fbaf3cf)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.7.4'>v0.7.4</a>
### 2026-04-23

### Chores
+ dependencies updated, [fad6de28](https://github.com/mrjackwills/belugasnooze_pi/commit/fad6de281c1005d9c691ca53c5b2e873eeea332f)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.7.3'>v0.7.3</a>
### 2026-03-07

### Chores
+ GitHub workflow dependencies updated, [bdc87e6e](https://github.com/mrjackwills/belugasnooze_pi/commit/bdc87e6e597e3a63d57ebab929aa00f39206e825)
+ update Docker memory limit, [74be4551](https://github.com/mrjackwills/belugasnooze_pi/commit/74be455113d4ec60af2f8a4d39089c46f9116548)
+ dependencies updated, [fdb988f8](https://github.com/mrjackwills/belugasnooze_pi/commit/fdb988f8f33a2d447672c1eb8bc47fe583dbe255)

### Fixes
+ remove docker max log size, [cf87baa6](https://github.com/mrjackwills/belugasnooze_pi/commit/cf87baa6519ec3041bcf97f047c3ea9328cb569b)
+ run.sh chmod, [68958fc1](https://github.com/mrjackwills/belugasnooze_pi/commit/68958fc1fb3843a902233ef38b56323e42290bbd)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.7.2'>v0.7.2</a>
### 2026-01-19

### Chores
+ Cargo.toml linting fix, [5587bbac](https://github.com/mrjackwills/belugasnooze_pi/commit/5587bbac00a4bccfb616922d45d35de2650c7fe0)
+ dependencies updated, [2f22bd93](https://github.com/mrjackwills/belugasnooze_pi/commit/2f22bd938b896ffc5170605a475ebe5e1a3ecba2)
+ Dockerfile Alpine linux version bump, [8124b4b4](https://github.com/mrjackwills/belugasnooze_pi/commit/8124b4b4e1501f47b40aa8de35acb7e0b3d29e72)
+ GitHub workflow updated, [ac2854da](https://github.com/mrjackwills/belugasnooze_pi/commit/ac2854dae508333fcae6a178e7a6976821e4411d)

### Features
+ put macros in own mod, [ec68fac4](https://github.com/mrjackwills/belugasnooze_pi/commit/ec68fac493415f6df354533f5511d046973558f1)

### Fixes
+ change 5 minutes to 10, reset step on, [4c04c815](https://github.com/mrjackwills/belugasnooze_pi/commit/4c04c815ffe80772f9161dbcd0bfc52ce2299fa7)
+ spawning in main(), [514f6b4b](https://github.com/mrjackwills/belugasnooze_pi/commit/514f6b4ba6f7554435dedb203fa8e4b2bf7efca2)

### Refactors
+ use tokio_joins, [78c9e291](https://github.com/mrjackwills/belugasnooze_pi/commit/78c9e2911b7e69d84d50fd15198a0eb1244de2ab)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.7.1'>v0.7.1</a>
### 2025-11-13

### Fixes
+ debug statement removed, [57f0cb4a](https://github.com/mrjackwills/belugasnooze_pi/commit/57f0cb4a9e0c7dda8c3f664fe1c6edc9ffc0c101)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.7.0'>v0.7.0</a>
### 2025-11-13

### Chores
+ dependencies updated, [5c0839d6](https://github.com/mrjackwills/belugasnooze_pi/commit/5c0839d6da751586783840da79a6b59623fa0d4e), [707d7507](https://github.com/mrjackwills/belugasnooze_pi/commit/707d7507d9a5f1588d71b6efe767d932df3c3b85)

### Features
+ async_channels & CancelationToken, [db3a1a43](https://github.com/mrjackwills/belugasnooze_pi/commit/db3a1a43b90f68264b1fa1a447902c3dde5b9283), [2bc5a003](https://github.com/mrjackwills/belugasnooze_pi/commit/2bc5a0035bd8e0840a456272f34f92bf16532a34)

### Chores
+ Dependencies updated, [707d7507](https://github.com/mrjackwills/belugasnooze_pi/commit/707d7507d9a5f1588d71b6efe767d932df3c3b85)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.6.0'>v0.6.0</a>
### 2025-09-27

### Chores
+ dependencies updated, [1a6c420d](https://github.com/mrjackwills/belugasnooze_pi/commit/1a6c420d40a04946f1b9830e76de9df8b27fb2e5)

### Features
+ implement improved blinkt, for arm64 host, [db520ecc](https://github.com/mrjackwills/belugasnooze_pi/commit/db520ecc09801108890d55af6420ba4985b3a4eb)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.5.5'>v0.5.5</a>
### 2025-09-23

### Chores
+ GitHub workflow updated, [96bb9e36](https://github.com/mrjackwills/belugasnooze_pi/commit/96bb9e36106d7cf044b68c086499822ad34dbc5a), [465e90ba](https://github.com/mrjackwills/belugasnooze_pi/commit/465e90ba1dd2f8f9e6ace5bd5f9081507a586cff)
+ create_release.sh updated, [79c2beea](https://github.com/mrjackwills/belugasnooze_pi/commit/79c2beeace87ecc5e49577125d45fb5800b39392), [3db579aa](https://github.com/mrjackwills/belugasnooze_pi/commit/3db579aabcd47cc8623080de06f67981ad28d0eb)
+ dependencies updated, [b76a04d2](https://github.com/mrjackwills/belugasnooze_pi/commit/b76a04d2f4d7a32fe52a88f67a33774d8605349c), [c2e19f97](https://github.com/mrjackwills/belugasnooze_pi/commit/c2e19f97fb46476819ed238e9ce3623d308d3ddc)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.5.4'>v0.5.4</a>
### 2025-08-11

### Chores
+ Dockerfile updated, [819e2b8d](https://github.com/mrjackwills/belugasnooze_pi/commit/819e2b8d02dcb79ec9f528d9e3145c70504eaae4)
+ .devcontainer updated, [17e5fb22](https://github.com/mrjackwills/belugasnooze_pi/commit/17e5fb22df959fcc34257e824ce8ad7aca323e5e)
+ dependencies updated, [3140191f](https://github.com/mrjackwills/belugasnooze_pi/commit/3140191f444f02447558065c022be99b487b8eea)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.5.3'>v0.5.3</a>
### 2025-07-01

### Chores
+ dependencies updated, [5781fac3](https://github.com/mrjackwills/belugasnooze_pi/commit/5781fac3b2cc00c18e92858da6834afab2bf9935)
+ create_release.sh updated, [a092f0ab](https://github.com/mrjackwills/belugasnooze_pi/commit/a092f0ab9c0cae2b717bf8b41d30d279ef3ef11f)
+ _typos.toml updated, [8df3581f](https://github.com/mrjackwills/belugasnooze_pi/commit/8df3581f81afe841f05b5e71d4eff8d4e238be01)

### Refactors
+ add_alarm(), [6b65d22b](https://github.com/mrjackwills/belugasnooze_pi/commit/6b65d22b5d4eb4c874c6741ff9adb8714ea5a0a3)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.5.2'>v0.5.2</a>
### 2025-05-22

### Chores
+  Rust 1.87.0 linting, [02d215c8](https://github.com/mrjackwills/belugasnooze_pi/commit/02d215c864bba6b5c7d1ff4ebfbf68d890b939c0)
+ dependencies updated, [784b244b](https://github.com/mrjackwills/belugasnooze_pi/commit/784b244b7d26e11433f296c312e9e108f6aa363f)
+ .devcontainer updated, [9e4b529e](https://github.com/mrjackwills/belugasnooze_pi/commit/9e4b529e6b79d6a2f1731d42893ed10999534d8b), [a5dc6145](https://github.com/mrjackwills/belugasnooze_pi/commit/a5dc61453352d447ecd57d5038a9aaf247568007)

### Features
+ mimalloc, [6254b175](https://github.com/mrjackwills/belugasnooze_pi/commit/6254b17515f7873818546fcf0a88076a3b72efc4)

### Refactors
+ use smaller WSConnect error, [2d8d493d](https://github.com/mrjackwills/belugasnooze_pi/commit/2d8d493d6f1ad5a48ad5190c6cc7de3fae8ff427)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.5.1'>v0.5.1</a>
### 2025-04-06

### Chores
+ dependencies updated, [d019b257](https://github.com/mrjackwills/belugasnooze_pi/commit/d019b257592065157dc41f7d66af0860b0b0de54)
+ Rust 1.86 linting, [bcaa703f](https://github.com/mrjackwills/belugasnooze_pi/commit/bcaa703fe4df13a5fb348158a324d56dcec198c7)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.5.0'>v0.5.0</a>
### 2025-02-24

### Chores
+ .devcontainer updated, [67a93cb0](https://github.com/mrjackwills/belugasnooze_pi/commit/67a93cb03e03be8eadb57943d9774eeb2ffded6b)
+ dockerfile alpine version, [be5d1ab8](https://github.com/mrjackwills/belugasnooze_pi/commit/be5d1ab824d06002fa4259cdd2b209e97f0c0d53)
+ dependencies updated, [acb701ee](https://github.com/mrjackwills/belugasnooze_pi/commit/acb701eef394578cce375376c76757866dd5d3fa)

### Features
+ Rust 2024 edition, [901947eb](https://github.com/mrjackwills/belugasnooze_pi/commit/901947eb8598715162d1e0c814b5c16c9cc3e5c3)
+ use jiff for all time related methods, [ad2c0c48](https://github.com/mrjackwills/belugasnooze_pi/commit/ad2c0c48cd4b329ae01ba94b2ee44a0ef267f744)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.4.9'>v0.4.9</a>
### 2025-01-12

### Chores
+ dependencies updated, [4c41f712](https://github.com/mrjackwills/belugasnooze_pi/commit/4c41f7126117cf51727f7c7b630275f5d2ce85e4)
+ Rust 1.84 linting, [3f6260f6](https://github.com/mrjackwills/belugasnooze_pi/commit/3f6260f650aa1e3c6e366f049512dc042bd5be46)

### Refactors
+ use `sleep!` macro, [e937751b](https://github.com/mrjackwills/belugasnooze_pi/commit/e937751b76c4ead9ddad422e87c327fa1e55f60f)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.4.8'>v0.4.8</a>
### 2024-11-29

### Chores
+ dependencies updated, [a58ac052](https://github.com/mrjackwills/belugasnooze_pi/commit/a58ac05259793a7493a474df8b16bfaa109a5ee4)

### Features
+ spawn everything in main, [f63ebd71](https://github.com/mrjackwills/belugasnooze_pi/commit/f63ebd71d96c8a9b7fe320b0332b9db3b1344bea)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.4.7'>v0.4.7</a>
### 2024-10-19

### Chore
+ run.sh updated, [6eb63f3d](https://github.com/mrjackwills/belugasnooze_pi/commit/6eb63f3d92d8d1a1543652ffbe65a62e008aea57)
+ create_release.sh updated, [327b9bb0](https://github.com/mrjackwills/belugasnooze_pi/commit/327b9bb088f2e9ca966e41890db33f294478143c)
+ .devcontainer updated, [ff5238ba](https://github.com/mrjackwills/belugasnooze_pi/commit/ff5238ba952861ece7fa239beea921be6e8ce770)
+ dependencies updated, [532cab0f](https://github.com/mrjackwills/belugasnooze_pi/commit/532cab0f6f5d8eef9e61b6faede54c0805c18032)

### Features
+ use `S!` macro, [910a4e11](https://github.com/mrjackwills/belugasnooze_pi/commit/910a4e11a4aef3686e51953c267e0919a8a4e343)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.4.6'>v0.4.6</a>
### 2024-09-06

### Chores
+ Rust 1.81.0 linting, [021d77a2](https://github.com/mrjackwills/belugasnooze_pi/commit/021d77a2804f014fe5d622982aaf1be1d07119f9), [620790b3](https://github.com/mrjackwills/belugasnooze_pi/commit/620790b3720439f487942104df804953b82c5f0d)
+ .devcontainer updated, [7f13654e](https://github.com/mrjackwills/belugasnooze_pi/commit/7f13654e1f43ff9c41be0993693e346e9f5de9c4)
+ dependencies updated, [3833a779](https://github.com/mrjackwills/belugasnooze_pi/commit/3833a77957f4b22448e14202e1013ae5ea3af08f)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.4.5'>v0.4.5</a>
### 2024-06-17

### Fixes
+ tokio-tungstenite "rustls-tls-native" feature, [1353d393](https://github.com/mrjackwills/belugasnooze_pi/commit/1353d39344ce2eb5b1d132fc6e6670eaa25b79c9)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.4.4'>v0.4.4</a>
### 2024-06-17

### Chores
+ dependencies updated, [03b4fe8e](https://github.com/mrjackwills/belugasnooze_pi/commit/03b4fe8e9505e613fbfd4d4c1797231a11f8d151)

### Fixes
+ dockerfile version bump, and arg update, [6c70e0b6](https://github.com/mrjackwills/belugasnooze_pi/commit/6c70e0b6cf26961b3fe44cf3e626638c26172f28)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.4.3'>v0.4.3</a>
### 2024-05-06

### Chores
+ Rust 1.78.0 linting, [c73131f2](https://github.com/mrjackwills/belugasnooze_pi/commit/c73131f246280918c1f589da122539ad8142a6f1)
+ dependencies updated, [a7997f40](https://github.com/mrjackwills/belugasnooze_pi/commit/a7997f400dbfac011898be42a3613229a45551d7), [b8c3ed62](https://github.com/mrjackwills/belugasnooze_pi/commit/b8c3ed62529dba628d90416929ce0decf2452440)

### Refactors
+ create_release.sh dead code removed, [0d164ed3](https://github.com/mrjackwills/belugasnooze_pi/commit/0d164ed3f0eed7227f27d97eb18d6d0d44e146a5)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.4.2'>v0.4.2</a>
### 2024-04-01

### Chores
+ create_release v0.5.5, [256ed4a9](https://github.com/mrjackwills/belugasnooze_pi/commit/256ed4a9188cbc75741bbd5520fb45762723982c)
+ dependencies updated, [dacc542d](https://github.com/mrjackwills/belugasnooze_pi/commit/dacc542d5d8effdaece9e7c7f8d3202a4e2bc257), [9ceeb98b](https://github.com/mrjackwills/belugasnooze_pi/commit/9ceeb98b67a863bbbd435add26bb2c6ed8a64aae)

### Refactors
+ version removed from docker-compose, [cc9518d6](https://github.com/mrjackwills/belugasnooze_pi/commit/cc9518d6abeae0119e13a8c3bde9e8faf013a1dd)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.4.1'>v0.4.1</a>
### 2024-02-12

### Chores
+ create_release.sh v0.5.4, [4eb79fa8](https://github.com/mrjackwills/belugasnooze_pi/commit/4eb79fa873e5b1f50500fafbeab647f64a51547f), [48a338fb](https://github.com/mrjackwills/belugasnooze_pi/commit/48a338fb9f66a9cac72ce9c3c59a0bbf50af1666)
+ dependencies updated, [08209b2a](https://github.com/mrjackwills/belugasnooze_pi/commit/08209b2ac5905be255d0d97ec40bff2f0ac444e8)
+ run.sh updated, [636a35a4](https://github.com/mrjackwills/belugasnooze_pi/commit/636a35a4282a3d8d6d255ca0360dd01e0e5e5e4b)
+ GitHub workflow updated, [6afca52d](https://github.com/mrjackwills/belugasnooze_pi/commit/6afca52db71b4ee67ab6c010a5195ff51fc50a1e)

### Docs
+ README.md typo, [2b0cef36](https://github.com/mrjackwills/belugasnooze_pi/commit/2b0cef36d61b6d41c3d4205c9dc2824c9e363819)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.4.0'>v0.4.0</a>
### 2024-01-29

### Chores
+ Dockerfile alpine bump, [620d21a1](https://github.com/mrjackwills/belugasnooze_pi/commit/620d21a144fa279cf65c3c523a4ba0c13e056a5b)
+ GitHub workflow updated, [fc30b118](https://github.com/mrjackwills/belugasnooze_pi/commit/fc30b118dc3fb729891fa7745bd21a50fa8a2900)
+ create_release.sh v0.5.1, [54558fc9](https://github.com/mrjackwills/belugasnooze_pi/commit/54558fc90daab2344edd8647c46dec11f03d3a76)
+ .devcontainer updated, [743ad5c7](https://github.com/mrjackwills/belugasnooze_pi/commit/743ad5c714ec165490c94dbefe344834b640b9ca)
+ dependencies updated, [3a8fcbc3](https://github.com/mrjackwills/belugasnooze_pi/commit/3a8fcbc32a7ade96c3ee24d15cdb7a86a1e3d720), [7afc789c](https://github.com/mrjackwills/belugasnooze_pi/commit/7afc789c459b306729bde6157b2ecc7953950c88)
+ gitattributes updated, [c8c5896b](https://github.com/mrjackwills/belugasnooze_pi/commit/c8c5896b868e9ed421d4ed74068173100580e208)
+ create_release only build for armv6, [8f16ae45](https://github.com/mrjackwills/belugasnooze_pi/commit/8f16ae45b8da1e6954789e74cfe584e41b9b6ef5)
+ sql file formatted, [3afabbe0](https://github.com/mrjackwills/belugasnooze_pi/commit/3afabbe00276bdd7ca3b7be2e79a901a8bfa6abc)

### Features
+ Replace Alarm Schedule mutex with a messaging system, [d15a57fd](https://github.com/mrjackwills/belugasnooze_pi/commit/d15a57fd7df0c13de325f3475f67ad55821e400e)

### Fixes
+ AppEnv use TZ instead of TIMEZONE, [ac4a565b](https://github.com/mrjackwills/belugasnooze_pi/commit/ac4a565bb1b4fb6427cd21449ae8e559daca5d26)

### Tests
+ use test_setup/clean and uuids, [4dcd4968](https://github.com/mrjackwills/belugasnooze_pi/commit/4dcd4968c8b86b2556d914c781e6cb6881d80d72), [10ad10fa](https://github.com/mrjackwills/belugasnooze_pi/commit/10ad10fafc13f3b9e21148f4f1f8a041703d20bb)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.3.9'>v0.3.9</a>
### 2023-12-30

### Chores
+ Dependencies updated, [d4d68f27](https://github.com/mrjackwills/belugasnooze_pi/commit/d4d68f275dcb54c9f0cccbb878c59049c611bbe9), [3529f5c6](https://github.com/mrjackwills/belugasnooze_pi/commit/3529f5c623dbf57de10dd8558b731dd3495b7d4d)
+ .devcontainer updated, [cca0ec66](https://github.com/mrjackwills/belugasnooze_pi/commit/cca0ec66a708ea88413b485821f00ecbb537f4b4)

### Features
+ run.sh v0.1.0, [556bbea4](https://github.com/mrjackwills/belugasnooze_pi/commit/556bbea4a9901f66083bccceec74ff914a2d9f1e)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.3.8'>v0.3.8</a>
### 2023-11-17

### Chores
+ Rust 1.74.0 linting, [e165f0de](https://github.com/mrjackwills/belugasnooze_pi/commit/e165f0de6a15354c950ee73a07682670bc29545a)
+ .devcontainer updated, [97b2c3da](https://github.com/mrjackwills/belugasnooze_pi/commit/97b2c3daec41fb7a8190c8f49e91314660c2f901)
+ dependencies updated, [5d4f2bd4](https://github.com/mrjackwills/belugasnooze_pi/commit/5d4f2bd4977b1e3257ddae949a6289403b86cdca)
= GitHub workflow updated, [56ac6677](https://github.com/mrjackwills/belugasnooze_pi/commit/56ac6677ecba3f9a7843f6abd9c6ce14b9bfc889)

### Features
+ move Rust lints from main.rs to Cargo.toml, [a42b7212](https://github.com/mrjackwills/belugasnooze_pi/commit/a42b7212790deab5c9a7720fa506c89e10840e9a)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.3.7'>v0.3.7</a>
### 2023-10-05

### Chores
+ Rust 1.73 linting, [0e2a014f](https://github.com/mrjackwills/belugasnooze_pi/commit/0e2a014f5f0c693a59ce2dbbe06a34f2753273f1)
+ dependencies updated, [2e55d864](https://github.com/mrjackwills/belugasnooze_pi/commit/2e55d864a8d011dd11919d5b8191fe4c77c48087)

### Fixes
+ Alarm light actually turn off after 90 (d'oh), [dfe5df1d](https://github.com/mrjackwills/belugasnooze_pi/commit/dfe5df1dd8df22d29112deeec490372484ba861b)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.3.6'>v0.3.6</a>
### 2023-10-04

### Chores
+ dependencies updated, [4255733f](https://github.com/mrjackwills/belugasnooze_pi/commit/4255733f67fb03bc3bd4ed7128023a3ec9e60647)

### Features
+ light on limits increased, [4d57ed31](https://github.com/mrjackwills/belugasnooze_pi/commit/4d57ed31ec0530f626c557e2ce9a83f18cb7b977)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.3.5'>v0.3.5</a>
### 2023-08-24

### Chores
+ dependencies updated, [48fb11c6](https://github.com/mrjackwills/belugasnooze_pi/commit/48fb11c644e437aef1ec412a9fe56e94384e3b45), [5a3dce1f](https://github.com/mrjackwills/belugasnooze_pi/commit/5a3dce1f84c8ba8ab448ddd8977215a95580a19f)

### Features
+ rainbow env, [91730851](https://github.com/mrjackwills/belugasnooze_pi/commit/9173085184962bf795eee2b84c7c6bcf6a1d2700)

### Refactors
+ Rust 1.72.0 linting, [399883c3](https://github.com/mrjackwills/belugasnooze_pi/commit/399883c3ab4e31666b4ad79743e4868cb01d935f)
+ disable sql logging, [d2343477](https://github.com/mrjackwills/belugasnooze_pi/commit/d2343477c6d0394e2853c4b2a6ff92bdc58906e1)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.3.4'>v0.3.4</a>
### 2023-07-28

### Chores
+ create_release 0.3.0, [fecd0627](https://github.com/mrjackwills/belugasnooze_pi/commit/fecd06271433f7d807db1e61a57d5752b109650e)
+ dependencies updated, [be222bf5](https://github.com/mrjackwills/belugasnooze_pi/commit/be222bf511fa919bb600594a75be407e13a7d73a)

### Refactors
+ single folder files changed to files in `/src`, [289cd8b5](https://github.com/mrjackwills/belugasnooze_pi/commit/289cd8b5719ce6cd4705cf378f35d232b7975365)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.3.3'>v0.3.3</a>
### 2023-06-06

### Chores
+ dependencies updated, [5795c742](https://github.com/mrjackwills/belugasnooze_pi/commit/5795c742b926dc3eb201b048a2d072343801bb6c), [4d749d80](https://github.com/mrjackwills/belugasnooze_pi/commit/4d749d80fe61a1f7b84f8c417b77d2dad9d98537), [efe6881f](https://github.com/mrjackwills/belugasnooze_pi/commit/efe6881fad83feef30691cf2ded0df94231197af)

### Refactors
+  dead code removed, function params improved [107b7b55](https://github.com/mrjackwills/belugasnooze_pi/commit/107b7b5596602c5969b5c029692c9ceefbf60f4a)

### Reverts
+ .devcontainer sparse protocol now default, [c1ad3ed8](https://github.com/mrjackwills/belugasnooze_pi/commit/c1ad3ed8eb73b83e2872373181813eb3a64645db)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.3.2'>v0.3.2</a>
### 2023-05-11

### Chores
+ dependencies updated, [d319aaa5](https://github.com/mrjackwills/belugasnooze_pi/commit/d319aaa58abc954125fa64c35fca13f966f03166), [99b387e2](https://github.com/mrjackwills/belugasnooze_pi/commit/99b387e2c2dd3126a07793323ced4f4e664badab), [4a5c71d0](https://github.com/mrjackwills/belugasnooze_pi/commit/4a5c71d0e6cb78a1610d435e216fdb963a8f876d)
+ Dockerfile bump alpine to 3.18, [0c912980](https://github.com/mrjackwills/belugasnooze_pi/commit/0c91298028a3ef6f34e376f5d51b3534a061c30c)
+ dead code removed, [3c726e95](https://github.com/mrjackwills/belugasnooze_pi/commit/3c726e9563100016a6f9408050b0329c84568bb2)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.3.1'>v0.3.1</a>
### 2023-03-10

### Chores
+ Rust 1.68.0 linting, [ca2a085f](https://github.com/mrjackwills/belugasnooze_pi/commit/ca2a085f39a6540f69c2d970c03583300f093f73)
+ _typos.toml added, [18a49742](https://github.com/mrjackwills/belugasnooze_pi/commit/18a49742cde6b6a503458046658e4d5fcb7c089b)
+ create_release updated, [67aa26ea](https://github.com/mrjackwills/belugasnooze_pi/commit/67aa26eab028b7cad9fa130433fe5bd14665861d)
+ dependencies updated, [5356ed82](https://github.com/mrjackwills/belugasnooze_pi/commit/5356ed821941bae0564402cf33715324db6a2d95)
+ devcontainer updated, use sparse protocol index, [9f0fb6cd](https://github.com/mrjackwills/belugasnooze_pi/commit/9f0fb6cd06d69c9b72dc535eabb3bda9125fdf5e), [77c04170](https://github.com/mrjackwills/belugasnooze_pi/commit/77c041707f0a0657262b59c1d9512c76c5c8739f)
+ typos fixed, [1f576fe7](https://github.com/mrjackwills/belugasnooze_pi/commit/1f576fe7ab32f452b6edbaad4c8bc3b829e1a21e)

### Refactors
+ `unwrap_or(())` changed to `ok()`, [558fb205](https://github.com/mrjackwills/belugasnooze_pi/commit/558fb20589f7c23349ccba5814a8ca45e62b9e89)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.3.0'>v0.3.0</a>
### 2023-02-02

### Chores
+ dependencies updated, [dc5f837d](https://github.com/mrjackwills/belugasnooze_pi/commit/dc5f837d7c1fa7c93241c0d2d96482ae2289ade8)
+ dev container mount /dev/shm, [0ff14f5d](https://github.com/mrjackwills/belugasnooze_pi/commit/0ff14f5d007f1fe8c3d7672a8ceb746ae8b08398)
+ github action on main semver only, [013f87f6](https://github.com/mrjackwills/belugasnooze_pi/commit/013f87f68761cbc6c782c18a20a1757bd28d7835)

## Features
+ remove openssl dependency, [ba3ea537](https://github.com/mrjackwills/belugasnooze_pi/commit/ba3ea537aaf9d1a3f0f867d78cbb4e7e998c6455)
+ use a scratch Docker container, [fb844b56](https://github.com/mrjackwills/belugasnooze_pi/commit/fb844b56859117bd0740233d79e9e3c418f98be9)

### Refactors
+ linting, [82965e9b](https://github.com/mrjackwills/belugasnooze_pi/commit/82965e9baced9117e6e439703d20b27e0a126716)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.2.2'>v0.2.2</a>
### 2023-01-24

### Chores
+ dependencies updated, [4e9c84ec](https://github.com/mrjackwills/belugasnooze_pi/commit/4e9c84ec73cc25bf265dc8941fc080dfdc924d0c)

### Features
+ token request add timeout & useragent, [e598f6f6](https://github.com/mrjackwills/belugasnooze_pi/commit/e598f6f6ca8dd8feafff0aaa0edb268b05d13fa2)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.2.1'>v0.2.1</a>
### 2023-01-06

### Chores
+ dependencies updated, [3036cf7a](https://github.com/mrjackwills/belugasnooze_pi/commit/3036cf7a50168d7df9a696cedf7d88843451755f), [11bd312c](https://github.com/mrjackwills/belugasnooze_pi/commit/11bd312c08d3310454f145c16bfccfcdc2d9848d)

### Docs
+ comments & typos, [8c0235aa](https://github.com/mrjackwills/belugasnooze_pi/commit/8c0235aac0d72e1a03dc9c0c144093ccf37506cc)

### Features
+ log tests, [aec755e0](https://github.com/mrjackwills/belugasnooze_pi/commit/aec755e0fbcdaeda8a2676f66367860dd12408c9)
+ tracing log level into app_env, [740ef13f](https://github.com/mrjackwills/belugasnooze_pi/commit/740ef13f80c8a5ab496474b570235013f0df4055)

### Refactors
+ Dockerfile tweak, [b6b4603e](https://github.com/mrjackwills/belugasnooze_pi/commit/b6b4603e5dd85d41ac02316e53376f6df745b677)
+ lightstatus use relaxed ordering, [58100be2](https://github.com/mrjackwills/belugasnooze_pi/commit/58100be227b48bcc80bcf9e8825c6421ed7b7032)
+ is_connected removed, [9446df66](https://github.com/mrjackwills/belugasnooze_pi/commit/9446df66bc7c734a629973c78c97d9efccffc963)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.2.0'>v0.2.0</a>
### 2022-12-15

### Chores
+ lint with Rust 1.66, [af7229ac](https://github.com/mrjackwills/belugasnooze_pi/commit/af7229ac8e60a6f25e3e9f918c6335f1e807b0e6)
+ dependencies updated, [59867ee9](https://github.com/mrjackwills/belugasnooze_pi/commit/59867ee9cb6ceb1f4d1c93ab28f511b5014fa4c6), [0e0006a2](https://github.com/mrjackwills/belugasnooze_pi/commit/0e0006a25f3ad464ecfcea21754e3dddf29c7a52)

### Docs
+ workflow comments, [faff6b06](https://github.com/mrjackwills/belugasnooze_pi/commit/faff6b06bc023bce8809e49a263387bdae92c92e)

### Features
+ use EnvTimeZone, [ccd287da](https://github.com/mrjackwills/belugasnooze_pi/commit/ccd287dacf1dbff6c78bdfe932b6fd25ff9de891)
+ github action cache, [5497cfd1](https://github.com/mrjackwills/belugasnooze_pi/commit/5497cfd1a299d1b03effea52593c53d378509ecf)

### Fixes
+ docker-compose typo, [7d9f76fe](https://github.com/mrjackwills/belugasnooze_pi/commit/7d9f76fe75f2ece9d308b70c1876a36edc229a0b)

### Refactors
+ use saturating_sub in alarm loop to calculate time to sleep for, [29db696b](https://github.com/mrjackwills/belugasnooze_pi/commit/29db696bd457b62553d55d7dc77bc1359b9e1523)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.1.9'>v0.1.9</a>
### 2022-11-23

### Chores
+ use dtolnay/rust-toolchain in github workflow, [37ca2413](https://github.com/mrjackwills/belugasnooze_pi/commit/37ca24139480fbd1701330f1f5790cbf7972e88b)
+ dead code removed, [2c4e0d45](https://github.com/mrjackwills/belugasnooze_pi/commit/2c4e0d4524676a68e1e8939df1809ba286a77044)
+ docker container alpine v3.17, [f34bcf84](https://github.com/mrjackwills/belugasnooze_pi/commit/f34bcf84800db6c1ce220fbcfc4a43b8eec47d80)
+ dependencies updated, rand removed, [f74664e7](https://github.com/mrjackwills/belugasnooze_pi/commit/f74664e74d0cf20a52681a2c3d7ba372821faa84)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.1.8'>v0.1.8</a>
### 2022-11-13

### Fix
+ create_release.sh fix, [a3098998](https://github.com/mrjackwills/belugasnooze_pi/commit/a3098998bb588835ceb1a189c078a5e85ceffb14)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.1.7'>v0.1.7</a>
### 2022-11-13

### Chores
+ update rust, aggressive linting, [89b28a17](https://github.com/mrjackwills/belugasnooze_pi/commit/89b28a175958fe7890cfd9799956d41ab2b5732c)
+ create_release.sh v0.1.0, [2682f563](https://github.com/mrjackwills/belugasnooze_pi/commit/2682f563610c64c61b13355ed19d04d1adbb74a6)

### Features
+ remove stored offset, calculate each time needed, [05777779](https://github.com/mrjackwills/belugasnooze_pi/commit/05777779e575afb79ffdc7b122c2056093e811f6)

### Fixes
+ create_release.sh duplicate comma, [e8ff6748](https://github.com/mrjackwills/belugasnooze_pi/commit/e8ff674806d462b4052be58a8da30cf167959abe)

### Refactors
+ dead code removed, [c38b4dff](https://github.com/mrjackwills/belugasnooze_pi/commit/c38b4dff59e09e4c277795e2ad39968e92bf646f)

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.1.6'>v0.1.6</a>
### 2022-10-12

### Fixes
+ Rebuild due to tag issue

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.1.5'>v0.1.5</a>
### 2022-10-12

### Chores
+ create_release.sh sleep to enable Cargo.lock to update, [4cf84590](https://github.com/mrjackwills/belugasnooze_pi/commit/4cf84590972ac8fa14c273d71ced4656e8cd15a0),

### Refactors
+ auto_close remove internal messaging, [c2d645f0](https://github.com/mrjackwills/belugasnooze_pi/commit/c2d645f0a8b6572f1823f0d14b1ac0fdb1cedf92),

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.1.4'>v0.1.4</a>
### 2022-10-12

### Chores
+ Cargo.lock tracked, [3fe9a8db](https://github.com/mrjackwills/belugasnooze_pi/commit/3fe9a8db697cf8d06dc8f13963ba0d12f5bde400),
+ dev container install cross, [4e900f34](https://github.com/mrjackwills/belugasnooze_pi/commit/4e900f3419eb88b33018ea612e227f1c2800f33d),

### Features
+ autoclose after 40 seconds in no ping received, [70991a5c](https://github.com/mrjackwills/belugasnooze_pi/commit/70991a5c9df08d3526b5da589012993a541e02ea),

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.1.3'>v0.1.3</a>
### 2022-10-08

### Chores
+ dev container updated, [81b917a9](https://github.com/mrjackwills/belugasnooze_pi/commit/81b917a9c4029cda3a3cbb2c59cd3f39f3c92d70),

### Refactors
+ dead code removed, [24c0578d](https://github.com/mrjackwills/belugasnooze_pi/commit/24c0578db006b6e6684a10a5bd236c44da0d0535),
+ into_iter().map, [522185e6](https://github.com/mrjackwills/belugasnooze_pi/commit/522185e65844caefac9c53ae86e4873e455a3dc7),
+ remove async from parse_env, [66f7f9aa](https://github.com/mrjackwills/belugasnooze_pi/commit/66f7f9aaa0128cc164d873253f06bf025eb6b2e8),


# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.1.2'>v0.1.2</a>
### 2022-09-27

### Fixes
+ .env typo fix, [848a4a6b](https://github.com/mrjackwills/belugasnooze_pi/commit/848a4a6b6fd5ce3ef80393bbfec190c1978e6290),

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.1.1'>v0.1.1</a>
### 2022-09-27

### Chores
+ .gitignore updated, [5002bd5c](https://github.com/mrjackwills/belugasnooze_pi/commit/5002bd5c5ad720c03233195ef91e23d0b293a8e5),

### Features
+ read env from a docker Read Only mount, or local.env, [cc0adf60](https://github.com/mrjackwills/belugasnooze_pi/commit/cc0adf608fdd8637b0b9644accfdc61a6ddaab4f),

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.1.0'>v0.1.0</a>
### 2022-09-27

### Docs
+ readme updated, [55ca5424](https://github.com/mrjackwills/belugasnooze_pi/commit/55ca5424f59a66bcb73843eff574cd58a69996a4),
+ readme.md typo, [58706612](https://github.com/mrjackwills/belugasnooze_pi/commit/587066128e868d82657229642af05ce08930e04c),

### Chores
+ anyhow import removed, [e2982862](https://github.com/mrjackwills/belugasnooze_pi/commit/e2982862903d96b4e2de95b182c6adcdbcb69ff0),
+ dependencies updated, [a332282d](https://github.com/mrjackwills/belugasnooze_pi/commit/a332282d32fc2d4181f1171d58f5728388282561), [07e54204](https://github.com/mrjackwills/belugasnooze_pi/commit/07e542049d1567e20a7d57350454ed7c8f753419),

### Features
+ use new staticpi protocol, [c335e530](https://github.com/mrjackwills/belugasnooze_pi/commit/c335e530f70cbf1c803552be64f766bff152ef6b),
+ use AppError for all errors, [5ae8a63c](https://github.com/mrjackwills/belugasnooze_pi/commit/5ae8a63c4d485ce5993152e559cf6125ff053376),
+ anyhow removed, AppError enum used, [1a29406f](https://github.com/mrjackwills/belugasnooze_pi/commit/1a29406f7786ac375d59128f0a186fc4bcb2e939),

### Fixes
+ create_release update version numbers & Dockerfile location, [72cd427e](https://github.com/mrjackwills/belugasnooze_pi/commit/72cd427e14b29d7e55ebdbcf81d127ff141ce88f),
+ sql connection settings updated, mod sql > mod db, [23ad29c7](https://github.com/mrjackwills/belugasnooze_pi/commit/23ad29c7e583574f9333419590618f3de3cc8239),

### Refactors
+ dead code removed, [45b1b648](https://github.com/mrjackwills/belugasnooze_pi/commit/45b1b648d35f6f758ab0323b1681defb4c20c66e),
+ incoming_ws_message match & consume, [9db74ac1](https://github.com/mrjackwills/belugasnooze_pi/commit/9db74ac114822bba640aab4e99486b12f34239ee),
+ rainbow colors made a const, [fe4b7951](https://github.com/mrjackwills/belugasnooze_pi/commit/fe4b79511d75830789506012e83d77cb40e84340),
+ location_logs removed, [1a751a46](https://github.com/mrjackwills/belugasnooze_pi/commit/1a751a4610c89166bbae66ff316cb2dd0d1ac094),

# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.0.2'>v0.0.2</a>
### 2022-08-02

### Features
+ Dockerfile download binary from github, [64908669](https://github.com/mrjackwills/belugasnooze_pi/commit/6490866919bc36640cdbc5fb33ca9a7ba5b9d895),

### Fixes
+ Aggressive linting, [82b2ea1b](https://github.com/mrjackwills/belugasnooze_pi/commit/82b2ea1b8a0effa7264e66e050c5ffb7555571ac),


# <a href='https://github.com/mrjackwills/belugasnooze_pi/releases/tag/v0.0.1'>v0.0.1</a>
### 2022-05-30

### Features

+ init commit
