# Environment
```sh
rustup target add \
    aarch64-linux-android \
    armv7-linux-androideabi \
    x86_64-linux-android \
    i686-linux-android
```
```sh
cargo install cargo-ndk
```

# Build
```sh
cargo ndk \
    -t aarch64-linux-android \
    -t armv7-linux-androideabi \
    -t x86_64-linux-android \
    -t i686-linux-android \
    -o ./jniLibs \
    build --release
```

```sh
cp -r jniLibs /run/media/doni/external/GITHUB/android-turing-smart-screen/turingsmartscreen/src/main/
```

Be happy :)
