---
title: "systemID"
path: /documentation/foundation/xmldtdnode/systemid
url: https://developer.apple.com/documentation/foundation/xmldtdnode/systemid
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# systemID

*Instance Property*

Returns the system identifier associated with the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var systemID: String? { get set }
```

## Return Value

The system identifier associated with the receiver.

## See Also

### Managing DTD Identifiers

- [`isExternal`](isexternal.md) — True if the system id is set. Valid for entities and notations.
- [`notationName`](notationname.md) — Returns the name of the notation associated with the receiver.
- [`publicID`](publicid.md) — Returns the public identifier associated with the receiver.
