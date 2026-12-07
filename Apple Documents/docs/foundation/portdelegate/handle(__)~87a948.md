---
title: "handle(_:)"
path: /documentation/foundation/portdelegate/handle(_:)
url: https://developer.apple.com/documentation/foundation/portdelegate/handle(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# handle(_:)

*Instance Method*

Processes a given incoming message on the port.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func handle(_ message: NSPortMessage)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

```swift
optional func handle(_ message: PortMessage)
```
*Platforms: Mac Catalyst, macOS*

## Parameters

- `message`: An incoming port message.

## Discussion

See [`Port`](../port.md) for more information.

The delegate should implement either [`handle(_:)`](handle(__)~87a948.md) or the [`NSMachPortDelegate`](../nsmachportdelegate.md) protocol method [`handleMachMessage(_:)`](../nsmachportdelegate/handlemachmessage(__)~bbd615.md). You must not implement both delegate methods.

## See Also

### Related Documentation

- [Distributed Objects Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DistrObjects/DistrObjects.html#//apple_ref/doc/uid/10000102i)
