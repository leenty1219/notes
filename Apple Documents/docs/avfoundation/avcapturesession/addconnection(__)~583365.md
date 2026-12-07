---
title: "addConnection(_:)"
path: /documentation/avfoundation/avcapturesession/addconnection(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/addconnection(_:)
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 2.1+"
---

# addConnection(_:)

*Instance Method*

Adds a connection to the capture session.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 2.1+

```swift
func addConnection(_ connection: AVCaptureConnection)
```

## Parameters

- `connection`: The capture connection to add to the session.

## Discussion

You can only add a capture connection to a session using this method if [`canAddConnection(_:)`](canaddconnection(__)~ad46da.md) returns [`true`](../../swift/true.md).

When using [`addInput(_:)`](addinput(__)~0334e7.md) or [`addOutput(_:)`](addoutput(__)~49346f.md), the session automatically forms connections between all compatible inputs and outputs. Manually adding connections is only necessary when adding an input or output with no connections.

## See Also

### Connecting inputs and outputs

- [`connections`](connections.md) — The connections between inputs and outputs that a capture session contains.
- [`canAddConnection(_:)`](canaddconnection(__)~ad46da.md) — Determines whether a you can add a connection to a capture session.
- [`addInputWithNoConnections(_:)`](addinputwithnoconnections(__)~6f0ea1.md) — Adds a capture input to a session without forming any connections.
- [`addOutputWithNoConnections(_:)`](addoutputwithnoconnections(__)~c87c26.md) — Adds a capture output to the session without forming any connections.
- [`removeConnection(_:)`](removeconnection(__)~595a56.md) — Removes a capture connection from the session.
- [`AVCaptureAudioChannel`](../avcaptureaudiochannel.md) — An object that monitors average and peak power levels for an audio channel in a capture connection.
