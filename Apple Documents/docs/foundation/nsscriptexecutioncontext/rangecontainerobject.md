---
title: "rangeContainerObject"
path: /documentation/foundation/nsscriptexecutioncontext/rangecontainerobject
url: https://developer.apple.com/documentation/foundation/nsscriptexecutioncontext/rangecontainerobject
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# rangeContainerObject

*Instance Property*

Sets the top-level container object for a range-specifier evaluation to a give object.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var rangeContainerObject: Any? { get set }
```

## Parameters

- `container`: The top-level container object for a range-specifier evaluation.

## Discussion

Instances of `NSRangeSpecifier` contain object specifiers representing the first or last element in a range of elements, and these specifiers are evaluated in the context of `container`.

## See Also

### Getting and setting the container object

- [`topLevelObject`](toplevelobject.md) — Sets the top-level object for an object-specifier evaluation.
- [`objectBeingTested`](objectbeingtested.md) — Sets the top-level container object currently being tested in a “whose” qualifier to a given object.
