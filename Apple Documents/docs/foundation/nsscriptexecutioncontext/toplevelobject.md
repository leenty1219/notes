---
title: "topLevelObject"
path: /documentation/foundation/nsscriptexecutioncontext/toplevelobject
url: https://developer.apple.com/documentation/foundation/nsscriptexecutioncontext/toplevelobject
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# topLevelObject

*Instance Property*

Sets the top-level object for an object-specifier evaluation.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var topLevelObject: Any? { get set }
```

## Parameters

- `anObject`: The top-level object for an object-specifier evaluation.

## See Also

### Getting and setting the container object

- [`objectBeingTested`](objectbeingtested.md) — Sets the top-level container object currently being tested in a “whose” qualifier to a given object.
- [`rangeContainerObject`](rangecontainerobject.md) — Sets the top-level container object for a range-specifier evaluation to a give object.
