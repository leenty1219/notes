---
title: "registeredContentTypesForOpenInPlace"
path: /documentation/foundation/nsitemprovider/registeredcontenttypesforopeninplace
url: https://developer.apple.com/documentation/foundation/nsitemprovider/registeredcontenttypesforopeninplace
kind: property
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# registeredContentTypesForOpenInPlace

*Instance Property*

Registered content types that the system can load as open-in-place files.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var registeredContentTypesForOpenInPlace: [UTType] { get }
```

## See Also

### Registering content types

- [`registeredContentTypes`](registeredcontenttypes.md) — Registered content types in the order the app registers each type.
- [`registeredContentTypes(conformingTo:)`](registeredcontenttypes(conformingto_)~5a7385.md) — Returns an array of registered content types that conform to a specified content type.
