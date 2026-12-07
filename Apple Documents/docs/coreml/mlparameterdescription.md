---
title: "MLParameterDescription"
path: /documentation/coreml/mlparameterdescription
url: https://developer.apple.com/documentation/coreml/mlparameterdescription
kind: class
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# MLParameterDescription

*Class*

A description of a model parameter that includes a default value and a constraint, if applicable.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
class MLParameterDescription
```

## Topics

### Describing the model parameter

- [`defaultValue`](mlparameterdescription/defaultvalue.md) — The default value for the parameter.
- [`key`](mlparameterdescription/key.md) — The key for this parameter description value.

### Constraining numeric values

- [`numericConstraint`](mlparameterdescription/numericconstraint.md) — The constraints of this paramter description value, if and only if the value is numerical.
- [`MLNumericConstraint`](mlnumericconstraint.md) — The value limitations of a number.

### Initializers

- [`init(coder:)`](mlparameterdescription/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Accessing update descriptions

- [`isUpdatable`](mlmodeldescription/isupdatable.md) — A Boolean value that indicates whether you can update the model with additional training.
- [`trainingInputDescriptionsByName`](mlmodeldescription/traininginputdescriptionsbyname.md) — A dictionary of the training input feature descriptions, which the model keys by the input’s name.
- [`parameterDescriptionsByKey`](mlmodeldescription/parameterdescriptionsbykey.md) — A dictionary of the descriptions for the model’s parameters.
