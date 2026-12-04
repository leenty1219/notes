---
title: "unarchiveFromDataTransformerName"
path: /documentation/foundation/nsvaluetransformername/unarchivefromdatatransformername
url: https://developer.apple.com/documentation/foundation/nsvaluetransformername/unarchivefromdatatransformername
kind: property
module: Foundation
platforms: "iOS 3.0+ (deprecated 12.0), iPadOS 3.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.3+ (deprecated 10.14), tvOS 9.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 5.0)"
---

# unarchiveFromDataTransformerName

*Type Property*

The name of the value transformer that attempts to unarchive data from an object you provide.

**Availability:** iOS 3.0+ (deprecated 12.0), iPadOS 3.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.3+ (deprecated 10.14), tvOS 9.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 5.0)

```swift
static let unarchiveFromDataTransformerName: NSValueTransformerName
```

## Discussion

The transformer this property references returns the [`NSData`](../nsdata.md) instance created by archiving the value. This transformer requires that an object supports [`NSCoding`](../nscoding.md) in order for the transformer to archive and unarchive.

## See Also

### Type Properties

- [`isNilTransformerName`](isniltransformername.md) — This value transformer returns true if the value is nil.
- [`isNotNilTransformerName`](isnotniltransformername.md) — This value transformer returns true if the value is non-nil.
- [`keyedUnarchiveFromDataTransformerName`](keyedunarchivefromdatatransformername.md) — The name of the value transformer that attempts to unarchive data stored inside a keyed archive in an object you provide. *(deprecated)*
- [`negateBooleanTransformerName`](negatebooleantransformername.md) — This value transformer negates a boolean value, transforming true to false and false to true.
- [`secureUnarchiveFromDataTransformerName`](secureunarchivefromdatatransformername.md) — The name of the value transformer that creates then returns an object by attempting to unarchive the data to a class that supports secure coding.
