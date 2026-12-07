---
title: "CGDataConsumerCallbacks"
path: /documentation/coregraphics/cgdataconsumercallbacks
url: https://developer.apple.com/documentation/coregraphics/cgdataconsumercallbacks
kind: struct
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGDataConsumerCallbacks

*Structure*

A structure that contains pointers to callback functions that manage the copying of data for a data consumer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CGDataConsumerCallbacks
```

## Overview

The functions specified by the `CGDataConsumerCallbacks` structure are responsible for copying data that Core Graphics sends to your consumer and for handling the consumer’s basic memory management. You supply this structure to the function [`init(info:cbks:)`](cgdataconsumer/init(info_cbks_)~0dd62c.md) to create a data consumer.

## Topics

### Initializers

- [`init()`](cgdataconsumercallbacks/init().md)
- [`init(putBytes:releaseConsumer:)`](cgdataconsumercallbacks/init(putbytes_releaseconsumer_)~665b83.md)

### Instance Properties

- [`putBytes`](cgdataconsumercallbacks/putbytes.md) — A pointer to a function that copies data to the data consumer. For more information, see [`CGDataConsumerPutBytesCallback`](cgdataconsumerputbytescallback.md).
- [`releaseConsumer`](cgdataconsumercallbacks/releaseconsumer.md) — A pointer to a function that handles clean-up for the data consumer, or `NULL`.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Creating Data Consumers

- [`init(info:cbks:)`](cgdataconsumer/init(info_cbks_)~0dd62c.md) — Creates a data consumer that uses callback functions to write data.
- [`init(url:)`](cgdataconsumer/init(url_)~0e5440.md) — Creates a data consumer that writes data to a location specified by a URL.
- [`init(data:)`](cgdataconsumer/init(data_)~bd64cf.md) — Creates a data consumer that writes to a CFData object.
- [`CGDataConsumerPutBytesCallback`](cgdataconsumerputbytescallback.md) — Copies data from a Core Graphics-supplied buffer into a data consumer.
- [`CGDataConsumerReleaseInfoCallback`](cgdataconsumerreleaseinfocallback.md) — Releases any private data or resources associated with the data consumer.
