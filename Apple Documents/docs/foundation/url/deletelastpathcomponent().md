---
title: "deleteLastPathComponent()"
path: /documentation/foundation/url/deletelastpathcomponent()
url: https://developer.apple.com/documentation/foundation/url/deletelastpathcomponent()
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# deleteLastPathComponent()

*Instance Method*

Returns a URL constructed by removing the last path component of self.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
mutating func deleteLastPathComponent()
```

## Discussion

This function may either remove a path component or append `/..`.

If the URL has an empty path (e.g., `http://www.example.com`), then this function will do nothing.

## See Also

### Removing path components

- [`deletingLastPathComponent()`](deletinglastpathcomponent().md) — Returns a URL constructed by removing the last path component of self.
