---
title: "NSValueTransformerName"
path: /documentation/foundation/nsvaluetransformername
url: https://developer.apple.com/documentation/foundation/nsvaluetransformername
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSValueTransformerName

*Structure*

Named value transformers defined by `NSValueTransformer`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct NSValueTransformerName
```

## Topics

### Type Properties

- [`isNilTransformerName`](nsvaluetransformername/isniltransformername.md) — This value transformer returns true if the value is nil.
- [`isNotNilTransformerName`](nsvaluetransformername/isnotniltransformername.md) — This value transformer returns true if the value is non-nil.
- [`keyedUnarchiveFromDataTransformerName`](nsvaluetransformername/keyedunarchivefromdatatransformername.md) — The name of the value transformer that attempts to unarchive data stored inside a keyed archive in an object you provide. *(deprecated)*
- [`negateBooleanTransformerName`](nsvaluetransformername/negatebooleantransformername.md) — This value transformer negates a boolean value, transforming true to false and false to true.
- [`unarchiveFromDataTransformerName`](nsvaluetransformername/unarchivefromdatatransformername.md) — The name of the value transformer that attempts to unarchive data from an object you provide. *(deprecated)*
- [`secureUnarchiveFromDataTransformerName`](nsvaluetransformername/secureunarchivefromdatatransformername.md) — The name of the value transformer that creates then returns an object by attempting to unarchive the data to a class that supports secure coding.

### Initializers

- [`init(_:)`](nsvaluetransformername/init(__)~00a2b9.md)
- [`init(rawValue:)`](nsvaluetransformername/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Using the Name-Based Registry

- [`setValueTransformer(_:forName:)`](valuetransformer/setvaluetransformer(__forname_)~f75393.md) — Registers the provided value transformer with a given identifier.
- [`init(forName:)`](valuetransformer/init(forname_)~9cf431.md) — Returns the value transformer identified by a given identifier.
- [`valueTransformerNames()`](valuetransformer/valuetransformernames().md) — Returns an array of all the registered value transformers.
