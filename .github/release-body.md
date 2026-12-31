### 2026-12-31

### Chores
+ dependencies updated, [29246b29afc69c794b6af0a8fb437ccd9353551b], [656df562db5abb58ef7a50382cd735262b1bcba7]
+ GitHub workflow updated, [c10dea94b3341712f7b59dd4f4d6dc148efc753c]
+ Rust version bump, [c5df145258ac4d2cb93dd819e5b66588f8553634]
+ Dockerfiles updated, [feb38d71409be9fafa0dc58aeaeeca1527314dc3]

### Features
+ use crossfire rather than async_channel, [d6fa503233140affbd9845b19e3ed2161f0f52b1]

### Fixes
+ unblock message loop during reconnect, [457951767b4e25bc6e73839fab29f26343b2248a]
+ _typos ignore CHANGELOG.md git commits, [80b70a3fd955236a15fa61ebd6da3981f6792a74]
+ add timeout to get_led_status, [bcb09a204c9ec1aed9f21932040a62756b4d3582]
+ add timeout to ws socket sender, [173c1b7ba88330cacd9c9b2f67d30cfec450d244]
+ app_error typos, [8a31698ee76473834f3962b6968b321edb9db64c]
+ Cargo.toml deb metadata, [c9b6f095cc456211c230af05c88b5eed864ac513]
+ change uptime to u64, [aa8b8db9215178885d010fc116926cb316445464]
+ don't allow empty alarms vec, [610e01f530015b94203dbc7a6fcfcdb867f9ec5a]
+ light loop, [9f07e94e55c904efec14e6faabafc99f1c7cb696]
+ order alarms by day, [120c9ddf36e6bc4ec4fb5f446b8dc0d0b4f03a3e]
+ run.sh add GREEN value, [f4c9cc39e6179e642d41f47369b6cc896423bccf]
+ atomic writes and explicit results, [ea2b5939296146f4c24b9295fbbf169dbcfc1f63]
+ handle token errors, [4d58622088711e3fe685c839e9809202036926fc]
+ serve timezone list from backend, [5d3d752b6607f802edfb567b0a5047a91b0c149d]
+ resync connect time and timers, [9fb305d5b237eb1bc3e0a784ff1902ba5966fb36]
+ enforce one socket and cancel old tasks, [a169be12ddc8c7ae2d822d443c3c9275539b5339]
+ order commands, correlate replies, broadcast light state, [9b4cac30341d97d649817a16811ac28b8a6b7fef]

### Refactors
+ dead code removed, [1248707945eaf9c48739cec59de5a0b87759931d]
+ Dockerfile setup, [438fee642b6dc6d98911d63a2a560f33920c5f9e]
+ ModelTimezone time & day, [8fad49e8e9f3554beadcdfe3a53fe8397af530bb]
+ align alarm fields, [ed21829ceda478f40adba39285e55d4db1f1f273]

### Reverts
+ remove statusfile, [4dc2713965ca0fd889ac7f604f9bd77e7c874dfd]

### Tests
+ cleanup filename fix, [ba1db46cac082d00f080892bbfa6c2a66317356a]
+ db shm typo, [ff225ac99163fdae68a7df9c6ad7cea47111a47a]
+ fixed wrong malformed json value, [32d9ff2dd3e179b2e8b32b8cdcbca3e476bef46b]

see <a href='https://github.com/mrjackwills/belugasnooze_pi/blob/main/CHANGELOG.md'>CHANGELOG.md</a> for more details
