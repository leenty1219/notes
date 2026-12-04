---
title: "urlForImageResource(_:)"
path: /documentation/foundation/bundle/urlforimageresource(_:)
url: https://developer.apple.com/documentation/foundation/bundle/urlforimageresource(_:)
kind: method
module: Foundation
platforms: "macOS 10.6+"
---

# urlForImageResource(_:)

*Instance Method*

Returns the location of the specified image resource as an NSURL.

**Availability:** macOS 10.6+

```swift
func urlForImageResource(_ name: NSImage.Name) -> URL?
```

## Parameters

- `name`: The name of the image resource file. Including a filename extension is optional.

## Return Value

An `NSURL` for the resource file or `nil` if the file was not found.

## See Also

### Finding image resources

- [`pathForImageResource(_:)`](pathforimageresource(__)~e8cec9.md) — Returns the location of the specified image resource file.
- [`image(forResource:)`](image(forresource_)~51cd21.md) — Returns an `NSImage` instance associated with the specified name, which can be backed by multiple files representing different resolution versions of the image.
