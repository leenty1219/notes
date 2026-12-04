---
title: "containerClassDescription"
path: /documentation/foundation/nsscriptobjectspecifier/containerclassdescription
url: https://developer.apple.com/documentation/foundation/nsscriptobjectspecifier/containerclassdescription
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# containerClassDescription

*Instance Property*

Sets the class description of the receiver’s container specifier to a given specifier.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var containerClassDescription: NSScriptClassDescription? { get set }
```

## Parameters

- `classDescription`: The class description of the receiver’s container specifier.

## See Also

### Getting, testing, and setting containers

- [`containerIsObjectBeingTested`](containerisobjectbeingtested.md) — Sets whether the receiver’s container should be an object involved in a filter reference or the top-level object.
- [`containerIsRangeContainerObject`](containerisrangecontainerobject.md) — Sets whether the receiver’s container is to be the container for a range specifier or a top-level object.
- [`container`](container.md) — Sets the container specifier of the receiver.
