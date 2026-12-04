---
title: "registeredContentTypes"
path: /documentation/foundation/nsitemprovider/registeredcontenttypes
url: https://developer.apple.com/documentation/foundation/nsitemprovider/registeredcontenttypes
kind: property
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# registeredContentTypes

*Instance Property*

Registered content types in the order the app registers each type.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var registeredContentTypes: [UTType] { get }
```

## Discussion

You app should register content types in order of fidelity. The system uses content types that appear earlier in the array.

## See Also

### Registering content types

- [`registeredContentTypesForOpenInPlace`](registeredcontenttypesforopeninplace.md) — Registered content types that the system can load as open-in-place files.
- [`registeredContentTypes(conformingTo:)`](registeredcontenttypes(conformingto_)~5a7385.md) — Returns an array of registered content types that conform to a specified content type.
