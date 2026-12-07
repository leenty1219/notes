---
title: "publicID"
path: /documentation/foundation/xmldtdnode/publicid
url: https://developer.apple.com/documentation/foundation/xmldtdnode/publicid
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# publicID

*Instance Property*

Returns the public identifier associated with the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var publicID: String? { get set }
```

## Return Value

The public identifier associated with the receiver.

## Discussion

The public ID is applicable to entities and notations.

## See Also

### Managing DTD Identifiers

- [`isExternal`](isexternal.md) — True if the system id is set. Valid for entities and notations.
- [`notationName`](notationname.md) — Returns the name of the notation associated with the receiver.
- [`systemID`](systemid.md) — Returns the system identifier associated with the receiver.
