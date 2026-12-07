---
title: "CFStreamPropertyKey"
path: /documentation/corefoundation/cfstreampropertykey
url: https://developer.apple.com/documentation/corefoundation/cfstreampropertykey
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStreamPropertyKey

*Structure*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFStreamPropertyKey
```

## Topics

### Type Properties

- [`appendToFile`](cfstreampropertykey/appendtofile.md) — Value is a `CFBoolean` value that indicates whether to append the written data to a file, if it already exists, rather than to replace its contents.
- [`dataWritten`](cfstreampropertykey/datawritten.md) — Value is a `CFData` object that contains all the bytes written to a writable memory stream. You cannot modify this value.
- [`fileCurrentOffset`](cfstreampropertykey/filecurrentoffset.md) — Value is a `CFNumber` object containing the current file offset.
- [`socketNativeHandle`](cfstreampropertykey/socketnativehandle.md) — Value is a `CFData` object that contains the native handle for a socket stream—of type [`CFSocketNativeHandle`](cfsocketnativehandle.md)—to which the socket stream is connected.
- [`socketRemoteHostName`](cfstreampropertykey/socketremotehostname.md) — Value is a `CFString` object containing the name of the host to which the socket stream is connected or `NULL` if unknown.
- [`socketRemotePortNumber`](cfstreampropertykey/socketremoteportnumber.md) — Value is a `CFNumber` object containing the remote port number to which the socket stream is connected or `NULL` if unknown.

### Initializers

- [`init(_:)`](cfstreampropertykey/init(__)~00a2b9.md)
- [`init(rawValue:)`](cfstreampropertykey/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data Types

- [`CFAllocatorTypeID`](cfallocatortypeid.md)
- [`CFCalendarIdentifier`](cfcalendaridentifier.md)
- [`CFDateFormatterKey`](cfdateformatterkey.md)
- [`CFErrorDomain`](cferrordomain.md)
- [`CFLocaleIdentifier`](cflocaleidentifier.md)
- [`CFLocaleKey`](cflocalekey.md)
- [`CFNotificationName`](cfnotificationname.md)
- [`CFNumberFormatterKey`](cfnumberformatterkey.md)
- [`CFRunLoopMode`](cfrunloopmode.md)
- [`CFTypeRef`](cftyperef.md) — An untyped “generic” reference to any Core Foundation object.
