---
title: "notationName"
path: /documentation/foundation/xmldtdnode/notationname
url: https://developer.apple.com/documentation/foundation/xmldtdnode/notationname
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# notationName

*Instance Property*

Returns the name of the notation associated with the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var notationName: String? { get set }
```

## Return Value

The name of the notation associated with the receiver.

## Discussion

Notations are applicable to unparsed external entities, processing instructions, and some attribute values.

## See Also

### Managing DTD Identifiers

- [`isExternal`](isexternal.md) — True if the system id is set. Valid for entities and notations.
- [`publicID`](publicid.md) — Returns the public identifier associated with the receiver.
- [`systemID`](systemid.md) — Returns the system identifier associated with the receiver.
