---
title: "deletingLastPathComponent()"
path: /documentation/foundation/url/deletinglastpathcomponent()
url: https://developer.apple.com/documentation/foundation/url/deletinglastpathcomponent()
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# deletingLastPathComponent()

*Instance Method*

Returns a URL constructed by removing the last path component of self.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func deletingLastPathComponent() -> URL
```

## Discussion

This function may either remove a path component or append `/..`.

If the URL has an empty path (e.g., `http://www.example.com`), then this function will return the URL unchanged.

## See Also

### Removing path components

- [`deleteLastPathComponent()`](deletelastpathcomponent().md) — Returns a URL constructed by removing the last path component of self.
