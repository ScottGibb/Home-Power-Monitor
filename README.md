# Home Power Monitor

## Summary

## Cross Compilation (Pi 5 & Pi3 [Running Arch64])

```bash
cross build --release --target aarch64-unknown-linux-gnu
scp target/aarch64-unknown-linux-gnu/release/home_power_monitor pi@pilab.local:/home/pi/projects/Home-Power-Monitor
```
