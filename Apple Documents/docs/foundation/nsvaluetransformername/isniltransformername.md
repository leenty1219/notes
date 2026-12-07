---
title: "isNilTransformerName"
path: /documentation/foundation/nsvaluetransformername/isniltransformername
url: https://developer.apple.com/documentation/foundation/nsvaluetransformername/isniltransformername
kind: property
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isNilTransformerName

*Type Property*

This value transformer returns true if the value is nil.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let isNilTransformerName: NSValueTransformerName
```

## Discussion

This transformer is not reversible.

## See Also

### Type Properties

- [`isNotNilTransformerName`](isnotniltransformername.md) — This value transformer returns true if the value is non-nil.
- [`keyedUnarchiveFromDataTransformerName`](keyedunarchivefromdatatransformername.md) — The name of the value transformer that attempts to unarchive data stored inside a keyed archive in an object you provide. *(deprecated)*
- [`negateBooleanTransformerName`](negatebooleantransformername.md) — This value transformer negates a boolean value, transforming true to false and false to true.
- [`unarchiveFromDataTransformerName`](unarchivefromdatatransformername.md) — The name of the value transformer that attempts to unarchive data from an object you provide. *(deprecated)*
- [`secureUnarchiveFromDataTransformerName`](secureunarchivefromdatatransformername.md) — The name of the value transformer that creates then returns an object by attempting to unarchive the data to a class that supports secure coding.
