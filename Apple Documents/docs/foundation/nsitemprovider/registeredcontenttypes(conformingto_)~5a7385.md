---
title: "registeredContentTypes(conformingTo:)"
path: /documentation/foundation/nsitemprovider/registeredcontenttypes(conformingto:)
url: https://developer.apple.com/documentation/foundation/nsitemprovider/registeredcontenttypes(conformingto:)
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# registeredContentTypes(conformingTo:)

*Instance Method*

Returns an array of registered content types that conform to a specified content type.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func registeredContentTypes(conformingTo contentType: UTType) -> [UTType]
```

## Parameters

- `contentType`: The specified content type.

## Return Value

An array of registered content types.

## See Also

### Registering content types

- [`registeredContentTypes`](registeredcontenttypes.md) — Registered content types in the order the app registers each type.
- [`registeredContentTypesForOpenInPlace`](registeredcontenttypesforopeninplace.md) — Registered content types that the system can load as open-in-place files.
