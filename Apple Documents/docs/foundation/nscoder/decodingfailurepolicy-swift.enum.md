---
title: "NSCoder.DecodingFailurePolicy"
path: /documentation/foundation/nscoder/decodingfailurepolicy-swift.enum
url: https://developer.apple.com/documentation/foundation/nscoder/decodingfailurepolicy-swift.enum
kind: enum
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSCoder.DecodingFailurePolicy

*Enumeration*

Policies describing the action the coder should take when encountering decode failures.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum DecodingFailurePolicy
```

## Topics

### Failure Policies

- [`NSCoder.DecodingFailurePolicy.raiseException`](decodingfailurepolicy-swift.enum/raiseexception.md) — A failure policy that directs the coder to raise an exception.
- [`NSCoder.DecodingFailurePolicy.setErrorAndReturn`](decodingfailurepolicy-swift.enum/seterrorandreturn.md) — A failure policy that directs the coder to capture the failure as an error object.

### Initializers

- [`init(rawValue:)`](decodingfailurepolicy-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting a Coder

- [`allowsKeyedCoding`](allowskeyedcoding.md) — A Boolean value that indicates whether the receiver supports keyed coding of objects.
- [`containsValue(forKey:)`](containsvalue(forkey_)~c7b4d3.md) — Returns a Boolean value that indicates whether an encoded value is available for a string.
- [`decodingFailurePolicy`](decodingfailurepolicy-swift.property.md) — The action the coder should take when decoding fails.
