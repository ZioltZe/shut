# Overview
> Shut is a very, very simple program that displays three simple buttons.

![preview](/assets/shut.png)
### Button 1 : cancel
This button will quit the program.
### Button 2 : reboot
This button will call `systemctl reboot` to restart your device.
### Button 3 : shutdown
This button will call `systemctl poweroff` to shutdown your device.

# Installation

Step 1) you can get the binary from the repo and go to step 4, or do it yourself and go to step 2

Step 2) clone this repository

Step 3) run `cargo build --release`

Step 4) place the binary file inside your desired directory (preferably `/usr/bin/`)

Step 5) run `shut` to open the program

Step 6) optionally bind this command to a key, create a desktop file or use the `PKGBUILD` file to build it as a program
