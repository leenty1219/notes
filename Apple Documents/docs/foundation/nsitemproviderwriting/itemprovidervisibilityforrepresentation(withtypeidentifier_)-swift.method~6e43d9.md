---
title: "itemProviderVisibilityForRepresentation(withTypeIdentifier:)"
path: /documentation/foundation/nsitemproviderwriting/itemprovidervisibilityforrepresentation(withtypeidentifier:)-swift.method
url: https://developer.apple.com/documentation/foundation/nsitemproviderwriting/itemprovidervisibilityforrepresentation(withtypeidentifier:)-swift.method
kind: method
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# itemProviderVisibilityForRepresentation(withTypeIdentifier:)

*Instance Method*

Asks the item provider for the representation visibility specification for the given UTI.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
optional func itemProviderVisibilityForRepresentation(withTypeIdentifier typeIdentifier: String) -> NSItemProviderRepresentationVisibility
```

## Parameters

- `typeIdentifier`: A uniform type identifier (UTI).

## Return Value

A representation visibility specification for the given UTI.

## See Also

### Getting the representation visibility specification

- [`itemProviderVisibilityForRepresentation(withTypeIdentifier:)`](itemprovidervisibilityforrepresentation(withtypeidentifier_)-swift.type.method~30c80b.md) — Asks the item provider for the default representation visibility specification for the given UTI.
