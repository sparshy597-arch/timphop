//! Event-driven accessory reader. Slow Windows providers live in a disposable
//! process; the menu bar only reads an immutable cached snapshot.

#[cfg(test)]
mod tests;
mod usb;
