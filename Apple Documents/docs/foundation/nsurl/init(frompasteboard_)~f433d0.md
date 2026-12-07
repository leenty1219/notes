---
title: "init(fromPasteboard:)"
path: /documentation/foundation/nsurl/init(frompasteboard:)
url: https://developer.apple.com/documentation/foundation/nsurl/init(frompasteboard:)
kind: init
module: Foundation
platforms: "macOS 10.0+"
---

# init(fromPasteboard:)

*Initializer*

Reads an NSURL object off of the specified pasteboard.

**Availability:** macOS 10.0+

```swift
init?(fromPasteboard pasteBoard: NSPasteboard)
```
*Platforms: macOS*

```swift
init?(from pasteBoard: NSPasteboard)
```
*Platforms: macOS*

## Parameters

- `pasteBoard`: The target pasteboard.

## Return Value

A `NSURL` object, or `nil` if the pasteboard does not contain `NSURLPboardType` data.

## See Also

### Working with Pasteboards

- [`write(to:)`](write(to_)~d457d8.md) — Writes the URL to the specified pasteboard.
