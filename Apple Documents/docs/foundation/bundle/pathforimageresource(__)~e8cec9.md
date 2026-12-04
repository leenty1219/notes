---
title: "pathForImageResource(_:)"
path: /documentation/foundation/bundle/pathforimageresource(_:)
url: https://developer.apple.com/documentation/foundation/bundle/pathforimageresource(_:)
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# pathForImageResource(_:)

*Instance Method*

Returns the location of the specified image resource file.

**Availability:** macOS 10.0+

```swift
func pathForImageResource(_ name: NSImage.Name) -> String?
```

## Parameters

- `name`: The name of the image resource file, without any pathname information. Including a filename extension is optional.

## Return Value

The absolute pathname of the resource file or `nil` if the file is not found.

## Discussion

Image resources are those files in the bundle that are recognized by the `NSImage` class, including those that can be converted using the Image IO framework.

## See Also

### Related Documentation

- [`path(forResource:ofType:)`](path(forresource_oftype_)~a0c9d9.md) — Returns the full pathname for the resource identified by the specified name and file extension.

### Finding image resources

- [`urlForImageResource(_:)`](urlforimageresource(__)~597873.md) — Returns the location of the specified image resource as an NSURL.
- [`image(forResource:)`](image(forresource_)~51cd21.md) — Returns an `NSImage` instance associated with the specified name, which can be backed by multiple files representing different resolution versions of the image.
