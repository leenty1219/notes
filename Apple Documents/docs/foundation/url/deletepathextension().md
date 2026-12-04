---
title: "deletePathExtension()"
path: /documentation/foundation/url/deletepathextension()
url: https://developer.apple.com/documentation/foundation/url/deletepathextension()
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# deletePathExtension()

*Instance Method*

Returns a URL constructed by removing any path extension.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
mutating func deletePathExtension()
```

## Discussion

If the URL has an empty path (e.g., `http://www.example.com`), then this function will do nothing.

## See Also

### Removing a path extension

- [`deletingPathExtension()`](deletingpathextension().md) — Returns a URL constructed by removing any path extension.
