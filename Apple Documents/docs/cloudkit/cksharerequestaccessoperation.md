---
title: "CKShareRequestAccessOperation"
path: /documentation/cloudkit/cksharerequestaccessoperation
url: https://developer.apple.com/documentation/cloudkit/cksharerequestaccessoperation
kind: class
module: CloudKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CKShareRequestAccessOperation

*Class*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
class CKShareRequestAccessOperation
```

## Topics

### Initializers

- [`init()`](cksharerequestaccessoperation/init().md) — Creates a new, empty share request access operation.
- [`init(shareURLs:)`](cksharerequestaccessoperation/init(shareurls_)~12a546.md) — Creates a share request access operation configured with specified share URLs.

### Instance Properties

- [`perShareAccessRequestResultBlock`](cksharerequestaccessoperation/pershareaccessrequestresultblock.md) — The closure to execute when CloudKit processes a share access request.
- [`shareAccessRequestResultBlock`](cksharerequestaccessoperation/shareaccessrequestresultblock.md) — The closure to execute after CloudKit processes each share access request.
- [`shareURLs`](cksharerequestaccessoperation/shareurls.md) — The URLs of the shares to request access to.

## Relationships

### Inherits From

- [`CKOperation`](ckoperation.md) — The abstract base class for all operations that execute in a database.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
