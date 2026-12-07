---
title: "registerDataRepresentation(for:visibility:loadHandler:)"
path: /documentation/foundation/nsitemprovider/registerdatarepresentation(for:visibility:loadhandler:)
url: https://developer.apple.com/documentation/foundation/nsitemprovider/registerdatarepresentation(for:visibility:loadhandler:)
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# registerDataRepresentation(for:visibility:loadHandler:)

*Instance Method*

Registers a data-backed representation for an item, specifiying item visibility and a load handler.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func registerDataRepresentation(for contentType: UTType, visibility: NSItemProviderRepresentationVisibility = .all, loadHandler: @escaping @Sendable (@escaping (Data?, (any Error)?) -> Void) -> Progress?)
```

## See Also

### Registering data

- [`registerDataRepresentation(forTypeIdentifier:visibility:loadHandler:)`](registerdatarepresentation(fortypeidentifier_visibility_loadhandler_)~44bb0b.md) — Registers a data-backed representation for an item, specifiying item visibility and a load handler.
- [`registerItem(forTypeIdentifier:loadHandler:)`](registeritem(fortypeidentifier_loadhandler_)~337965.md) — Lazily registers an item, according to the item provider type coercion policy. *(deprecated)*
