---
title: "isNotNilTransformerName"
path: /documentation/foundation/nsvaluetransformername/isnotniltransformername
url: https://developer.apple.com/documentation/foundation/nsvaluetransformername/isnotniltransformername
kind: property
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isNotNilTransformerName

*Type Property*

This value transformer returns true if the value is non-nil.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let isNotNilTransformerName: NSValueTransformerName
```

## Discussion

This transformer is not reversible.

## See Also

### Type Properties

- [`isNilTransformerName`](isniltransformername.md) — This value transformer returns true if the value is nil.
- [`keyedUnarchiveFromDataTransformerName`](keyedunarchivefromdatatransformername.md) — The name of the value transformer that attempts to unarchive data stored inside a keyed archive in an object you provide. *(deprecated)*
- [`negateBooleanTransformerName`](negatebooleantransformername.md) — This value transformer negates a boolean value, transforming true to false and false to true.
- [`unarchiveFromDataTransformerName`](unarchivefromdatatransformername.md) — The name of the value transformer that attempts to unarchive data from an object you provide. *(deprecated)*
- [`secureUnarchiveFromDataTransformerName`](secureunarchivefromdatatransformername.md) — The name of the value transformer that creates then returns an object by attempting to unarchive the data to a class that supports secure coding.
