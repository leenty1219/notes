---
title: "CFFileSecurityClearOptions"
path: /documentation/corefoundation/cffilesecurityclearoptions
url: https://developer.apple.com/documentation/corefoundation/cffilesecurityclearoptions
kind: struct
module: Core Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFFileSecurityClearOptions

*Structure*

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct CFFileSecurityClearOptions
```

## Topics

### Constants

- [`accessControlList`](cffilesecurityclearoptions/accesscontrollist.md) — Clear the access control list.
- [`group`](cffilesecurityclearoptions/group.md) — Clear the (POSIX) group ID.
- [`groupUUID`](cffilesecurityclearoptions/groupuuid.md) — Clear the group UUID (for the access control list).
- [`mode`](cffilesecurityclearoptions/mode.md) — Clear the file’s mode (POSIX permissions).
- [`owner`](cffilesecurityclearoptions/owner.md) — Clear the (POSIX) owner ID.
- [`ownerUUID`](cffilesecurityclearoptions/owneruuid.md) — Clear the owner UUID (for the access control list).

### Initializers

- [`init(rawValue:)`](cffilesecurityclearoptions/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Enumerations

- [`CFISO8601DateFormatOptions`](cfiso8601dateformatoptions.md)
- [`CFRunLoopRunResult`](cfrunlooprunresult.md)
- [`CFURLEnumeratorOptions`](cfurlenumeratoroptions.md) — Options for controlling enumerator behavior.
- [`CFURLEnumeratorResult`](cfurlenumeratorresult.md) — Result codes from the [`CFURLEnumeratorGetNextURL(_:_:_:)`](cfurlenumeratorgetnexturl(______)~998766.md) function.
- [`CGRectEdge`](cgrectedge.md)
