---
title: "registerDataRepresentation(forTypeIdentifier:visibility:loadHandler:)"
path: /documentation/foundation/nsitemprovider/registerdatarepresentation(fortypeidentifier:visibility:loadhandler:)
url: https://developer.apple.com/documentation/foundation/nsitemprovider/registerdatarepresentation(fortypeidentifier:visibility:loadhandler:)
kind: method
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# registerDataRepresentation(forTypeIdentifier:visibility:loadHandler:)

*Instance Method*

Registers a data-backed representation for an item, specifiying item visibility and a load handler.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
func registerDataRepresentation(forTypeIdentifier typeIdentifier: String, visibility: NSItemProviderRepresentationVisibility, loadHandler: @escaping @Sendable (@escaping @Sendable (Data?, (any Error)?) -> Void) -> Progress?)
```

## See Also

### Registering data

- [`registerDataRepresentation(for:visibility:loadHandler:)`](registerdatarepresentation(for_visibility_loadhandler_)~107a9d.md) — Registers a data-backed representation for an item, specifiying item visibility and a load handler.
- [`registerItem(forTypeIdentifier:loadHandler:)`](registeritem(fortypeidentifier_loadhandler_)~337965.md) — Lazily registers an item, according to the item provider type coercion policy. *(deprecated)*
