---
title: "canAddConnection(_:)"
path: /documentation/avfoundation/avcapturesession/canaddconnection(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/canaddconnection(_:)
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 2.1+"
---

# canAddConnection(_:)

*Instance Method*

Determines whether a you can add a connection to a capture session.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 2.1+

```swift
func canAddConnection(_ connection: AVCaptureConnection) -> Bool
```

## Parameters

- `connection`: A connect object to test.

## Return Value

[`true`](../../swift/true.md) if you can add the connection; otherwise, [`false`](../../swift/false.md).

## See Also

### Connecting inputs and outputs

- [`connections`](connections.md) — The connections between inputs and outputs that a capture session contains.
- [`addConnection(_:)`](addconnection(__)~583365.md) — Adds a connection to the capture session.
- [`addInputWithNoConnections(_:)`](addinputwithnoconnections(__)~6f0ea1.md) — Adds a capture input to a session without forming any connections.
- [`addOutputWithNoConnections(_:)`](addoutputwithnoconnections(__)~c87c26.md) — Adds a capture output to the session without forming any connections.
- [`removeConnection(_:)`](removeconnection(__)~595a56.md) — Removes a capture connection from the session.
- [`AVCaptureAudioChannel`](../avcaptureaudiochannel.md) — An object that monitors average and peak power levels for an audio channel in a capture connection.
