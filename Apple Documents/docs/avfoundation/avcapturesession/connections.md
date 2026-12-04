---
title: "connections"
path: /documentation/avfoundation/avcapturesession/connections
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/connections
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+, visionOS 1.0+"
---

# connections

*Instance Property*

The connections between inputs and outputs that a capture session contains.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+, visionOS 1.0+

```swift
var connections: [AVCaptureConnection] { get }
```

## Discussion

A capture session automatically forms connections between inputs and outputs when you call the [`addInput(_:)`](addinput(__)~0334e7.md) or [`addOutput(_:)`](addoutput(__)~49346f.md) methods. You can explicitly add connections to a session by calling the [`addConnection(_:)`](addconnection(__)~583365.md) method.

## See Also

### Connecting inputs and outputs

- [`addConnection(_:)`](addconnection(__)~583365.md) — Adds a connection to the capture session.
- [`canAddConnection(_:)`](canaddconnection(__)~ad46da.md) — Determines whether a you can add a connection to a capture session.
- [`addInputWithNoConnections(_:)`](addinputwithnoconnections(__)~6f0ea1.md) — Adds a capture input to a session without forming any connections.
- [`addOutputWithNoConnections(_:)`](addoutputwithnoconnections(__)~c87c26.md) — Adds a capture output to the session without forming any connections.
- [`removeConnection(_:)`](removeconnection(__)~595a56.md) — Removes a capture connection from the session.
- [`AVCaptureAudioChannel`](../avcaptureaudiochannel.md) — An object that monitors average and peak power levels for an audio channel in a capture connection.
