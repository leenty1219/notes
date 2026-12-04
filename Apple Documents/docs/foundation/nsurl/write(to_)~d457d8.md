---
title: "write(to:)"
path: /documentation/foundation/nsurl/write(to:)
url: https://developer.apple.com/documentation/foundation/nsurl/write(to:)
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# write(to:)

*Instance Method*

Writes the URL to the specified pasteboard.

**Availability:** macOS 10.0+

```swift
func write(to pasteBoard: NSPasteboard)
```

## Parameters

- `pasteBoard`: The target pasteboard.

## Discussion

You must declare an `NSURLPboardType` data type for the pasteboard before invoking this method. Otherwise, the method returns without doing anything.

## See Also

### Related Documentation

- [`declareTypes(_:owner:)`](../../appkit/nspasteboard/declaretypes(__owner_)~1fa79e.md) — Prepares the receiver for a change in its contents by declaring the new types of data it will contain and a new owner.

### Working with Pasteboards

- [`init(fromPasteboard:)`](init(frompasteboard_)~f433d0.md) — Reads an NSURL object off of the specified pasteboard.
