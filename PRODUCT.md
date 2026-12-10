# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users
The owner of a jailbroken PS5 (FW 13.60), mostly on the console's own web browser with a controller, and also from a phone or computer on the same network. They manage and install their own game dumps.

## Product Purpose
Martos Loader is a PS5 payload with a web UI on port 8097. It scans drives and network shares for games and .pkg files, mounts and registers them on the home screen, installs packages straight from SMB shares (NAS), and manages ampr-emu-ng, backports, storage, files and the fan. Success: a game goes from a file on the NAS to a tile on the console with few steps and clear progress.

## Positioning
A single page served from the console itself, with no app or account, that browses a NAS library with covers and installs from it. The UI works with a controller D-pad.

## Operating Context
Used on a TV from a couch (controller, large targets, readable at distance) and on a phone or computer for longer sessions. Runs in the PS5 WebKit browser, so plain ES5 JS and no external requests. 11 interface languages.

## Capabilities and Constraints
Single file `src/ui.html`, gzip-embedded in the payload; no external assets or fonts. Controller focus, L2/R2 tab switching and inert handling for modals must keep working. Existing behavior, element ids and texts stay; restyle is visual and layout only.

## Brand Commitments
Name: Martos Loader. Icon: the blue "M" with a loader ring on a deep blue background (ps5/icon0.png). Console-native, PlayStation-adjacent blue palette.

## Product Principles
1. Show progress and state clearly; the user is waiting on large transfers.
2. Covers and game names lead; chrome recedes.
3. Controller first, then pointer: big targets, visible focus.
4. Never block with decoration; the page loads from a console.

## Accessibility & Inclusion
Readable at TV distance; visible focus for the controller; honors reduced motion.
