---
title: "CFRunLoopRunResult"
path: /documentation/corefoundation/cfrunlooprunresult
url: https://developer.apple.com/documentation/corefoundation/cfrunlooprunresult
kind: enum
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopRunResult

*Enumeration*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CFRunLoopRunResult
```

## Topics

### Constants

- [`CFRunLoopRunResult.finished`](cfrunlooprunresult/finished.md) — The running run loop mode has no sources or timers to process.
- [`CFRunLoopRunResult.handledSource`](cfrunlooprunresult/handledsource.md) — A source has been processed. This value is returned only if the run loop was told to run only until a source was processed.
- [`CFRunLoopRunResult.stopped`](cfrunlooprunresult/stopped.md) — [`CFRunLoopStop(_:)`](cfrunloopstop(__)~e31255.md) was called on the run loop.
- [`CFRunLoopRunResult.timedOut`](cfrunlooprunresult/timedout.md) — The specified time interval for running the run loop has passed.

### Initializers

- [`init(rawValue:)`](cfrunlooprunresult/init(rawvalue_)~856649.md)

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
- [`CFURLEnumeratorOptions`](cfurlenumeratoroptions.md) — Options for controlling enumerator behavior.
- [`CFURLEnumeratorResult`](cfurlenumeratorresult.md) — Result codes from the [`CFURLEnumeratorGetNextURL(_:_:_:)`](cfurlenumeratorgetnexturl(______)~998766.md) function.
- [`CGRectEdge`](cgrectedge.md)
