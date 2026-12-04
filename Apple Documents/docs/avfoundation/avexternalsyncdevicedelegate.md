---
title: "AVExternalSyncDeviceDelegate"
path: /documentation/avfoundation/avexternalsyncdevicedelegate
url: https://developer.apple.com/documentation/avfoundation/avexternalsyncdevicedelegate
kind: protocol
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# AVExternalSyncDeviceDelegate

*Protocol*

Defines an interface for delegates of [`AVCaptureDeviceInput`](avcapturedeviceinput.md) to respond to events that occur when connecting, calibrating, and disconnecting external sync devices.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
protocol AVExternalSyncDeviceDelegate : NSObjectProtocol
```

## Topics

### Responding to device events

- [`externalSyncDevice(_:failedWithError:)`](avexternalsyncdevicedelegate/externalsyncdevice(__failedwitherror_)~fdfb4d.md)
- [`externalSyncDeviceStatusDidChange(_:)`](avexternalsyncdevicedelegate/externalsyncdevicestatusdidchange(__)~e4d97c.md) — Informs your delegate when the external sync device status has changed.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### External synchronization

- [`AVExternalSyncDevice`](avexternalsyncdevice.md) — An external sync device connected to a host device that can be used to drive the timing of an internal component, such as a camera sensor.
- [`AVExternalSyncDeviceStatus`](avexternalsyncdevicestatus.md) — Connection state of an external sync device
- [`AVExternalSyncDevice.DiscoverySession`](avexternalsyncdevice/discoverysession.md) — A means of discovering and monitoring connection / disconnection of external sync devices to the host.
