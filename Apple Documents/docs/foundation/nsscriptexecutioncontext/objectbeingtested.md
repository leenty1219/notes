---
title: "objectBeingTested"
path: /documentation/foundation/nsscriptexecutioncontext/objectbeingtested
url: https://developer.apple.com/documentation/foundation/nsscriptexecutioncontext/objectbeingtested
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# objectBeingTested

*Instance Property*

Sets the top-level container object currently being tested in a “whose” qualifier to a given object.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var objectBeingTested: Any? { get set }
```

## Parameters

- `object`: The top-level container object currently being tested.

## See Also

### Getting and setting the container object

- [`topLevelObject`](toplevelobject.md) — Sets the top-level object for an object-specifier evaluation.
- [`rangeContainerObject`](rangecontainerobject.md) — Sets the top-level container object for a range-specifier evaluation to a give object.
