---
title: "CFURLEnumeratorResult"
path: /documentation/corefoundation/cfurlenumeratorresult
url: https://developer.apple.com/documentation/corefoundation/cfurlenumeratorresult
kind: enum
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFURLEnumeratorResult

*Enumeration*

Result codes from the [`CFURLEnumeratorGetNextURL(_:_:_:)`](cfurlenumeratorgetnexturl(______)~998766.md) function.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CFURLEnumeratorResult
```

## Topics

### Constants

- [`CFURLEnumeratorResult.success`](cfurlenumeratorresult/success.md) — The enumerator was advanced successfully and returned a valid URL.
- [`CFURLEnumeratorResult.end`](cfurlenumeratorresult/end.md) — The enumeration is complete.
- [`CFURLEnumeratorResult.error`](cfurlenumeratorresult/error.md) — An error occurred during enumeration. The `error` parameter of the function is populated with error information.
- [`CFURLEnumeratorResult.directoryPostOrderSuccess`](cfurlenumeratorresult/directorypostordersuccess.md) — The recursive post-order enumerator returned the URL for a directory after having returned the URLs for all of the directory’s descendents.

### Initializers

- [`init(rawValue:)`](cfurlenumeratorresult/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Enumerations

- [`CFFileSecurityClearOptions`](cffilesecurityclearoptions.md)
- [`CFISO8601DateFormatOptions`](cfiso8601dateformatoptions.md)
- [`CFRunLoopRunResult`](cfrunlooprunresult.md)
- [`CFURLEnumeratorOptions`](cfurlenumeratoroptions.md) — Options for controlling enumerator behavior.
- [`CGRectEdge`](cgrectedge.md)
