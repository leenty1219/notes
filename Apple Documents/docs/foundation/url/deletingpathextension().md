---
title: "deletingPathExtension()"
path: /documentation/foundation/url/deletingpathextension()
url: https://developer.apple.com/documentation/foundation/url/deletingpathextension()
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# deletingPathExtension()

*Instance Method*

Returns a URL constructed by removing any path extension.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func deletingPathExtension() -> URL
```

## Discussion

If the URL has an empty path (e.g., `http://www.example.com`), then this function will return the URL unchanged.

## See Also

### Removing a path extension

- [`deletePathExtension()`](deletepathextension().md) — Returns a URL constructed by removing any path extension.
