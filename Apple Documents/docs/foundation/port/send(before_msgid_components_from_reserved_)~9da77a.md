---
title: "send(before:msgid:components:from:reserved:)"
path: /documentation/foundation/port/send(before:msgid:components:from:reserved:)
url: https://developer.apple.com/documentation/foundation/port/send(before:msgid:components:from:reserved:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# send(before:msgid:components:from:reserved:)

*Instance Method*

This method is provided for subclasses that have custom types of `NSPort`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func send(before limitDate: Date, msgid msgID: Int, components: NSMutableArray?, from receivePort: Port?, reserved headerSpaceReserved: Int) -> Bool
```

## Parameters

- `limitDate`: The last instant that a message may be sent.
- `msgID`: The message ID.
- `components`: The message components.
- `receivePort`: The receive port.
- `headerSpaceReserved`: The number of bytes reserved for the header.

## Discussion

`NSConnection` calls this method at the appropriate times. This method should not be called directly. This method could raise an `NSInvalidSendPortException`, `NSInvalidReceivePortException`, or an `NSPortSendException`, depending on the type of send port and the type of error.

## See Also

### Setting information

- [`send(before:components:from:reserved:)`](send(before_components_from_reserved_)~1215d4.md) — This method is provided for subclasses that have custom types of `NSPort`.
- [`reservedSpaceLength`](reservedspacelength.md) — The number of bytes of space reserved by the receiver for sending data.
