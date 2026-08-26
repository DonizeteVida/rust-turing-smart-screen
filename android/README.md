# Environment
```bash
rustup target add \
    aarch64-linux-android \
    armv7-linux-androideabi \
    x86_64-linux-android \
    i686-linux-android
```
```bash
cargo install cargo-ndk
```

# Build
```bash
cargo ndk \
    -t aarch64-linux-android \
    -t armv7-linux-androideabi \
    -t x86_64-linux-android \
    -t i686-linux-android \
    -o ./jniLibs \
    build --release
```

```bash
cp -r jniLibs $YOUR_OWN_PATH/android-turing-smart-screen/turingsmartscreen/src/main/
```

Be happy :)
