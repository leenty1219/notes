---
title: "appendingPathExtension(_:)"
path: /documentation/foundation/url/appendingpathextension(_:)
url: https://developer.apple.com/documentation/foundation/url/appendingpathextension(_:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# appendingPathExtension(_:)

*Instance Method*

Returns a URL by appending the specified path extension to self.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func appendingPathExtension(_ pathExtension: String) -> URL
```

## Parameters

- `pathExtension`: The extension to append.

## Discussion

If the URL has an empty path, such as `http://www.example.com`, this function returns an unchanged URL.

Certain special characters (for example, Unicode right-to-left marks) can’t be path extensions. If `pathExtension` contains any of those characters, the function returns an unchanged URL.

## See Also

### Adding a path extension

- [`appendPathExtension(_:)`](appendpathextension(__)~cbc84f.md) — Appends the specified path extension to self.
- [`appendPathExtension(for:)`](appendpathextension(for_)~afb321.md) — Appends the preferred path extension for the type you specify.
- [`appendingPathExtension(for:)`](appendingpathextension(for_)~a441a7.md) — Returns a URL by appending the preferred path extension for the type you specify to the URL’s last path component.
