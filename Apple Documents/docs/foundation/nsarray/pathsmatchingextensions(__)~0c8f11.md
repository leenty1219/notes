---
title: "pathsMatchingExtensions(_:)"
path: /documentation/foundation/nsarray/pathsmatchingextensions(_:)
url: https://developer.apple.com/documentation/foundation/nsarray/pathsmatchingextensions(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# pathsMatchingExtensions(_:)

*Instance Method*

Returns an array containing all the pathname elements in the receiving array that have filename extensions from a given array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func pathsMatchingExtensions(_ filterTypes: [String]) -> [String]
```

## Parameters

- `filterTypes`: An array of `NSString` objects containing filename extensions. The extensions should not include the dot (”.”) character.

## Return Value

An array containing all the pathname elements in the receiving array that have filename extensions from the `filterTypes` array.
