---
title: "addInputWithNoConnections(_:)"
path: /documentation/avfoundation/avcapturesession/addinputwithnoconnections(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/addinputwithnoconnections(_:)
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 2.1+"
---

# addInputWithNoConnections(_:)

*Instance Method*

Adds a capture input to a session without forming any connections.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 2.1+

```swift
func addInputWithNoConnections(_ input: AVCaptureInput)
```

## Parameters

- `input`: The capture input to add to the session.

## Discussion

You can call this method while the session is running.

In most cases, use the [`addInput(_:)`](addinput(__)~0334e7.md) method to add new inputs to a session. Call this method if you require fine-grained control over which inputs connect to which outputs.

## See Also

### Connecting inputs and outputs

- [`connections`](connections.md) — The connections between inputs and outputs that a capture session contains.
- [`addConnection(_:)`](addconnection(__)~583365.md) — Adds a connection to the capture session.
- [`canAddConnection(_:)`](canaddconnection(__)~ad46da.md) — Determines whether a you can add a connection to a capture session.
- [`addOutputWithNoConnections(_:)`](addoutputwithnoconnections(__)~c87c26.md) — Adds a capture output to the session without forming any connections.
- [`removeConnection(_:)`](removeconnection(__)~595a56.md) — Removes a capture connection from the session.
- [`AVCaptureAudioChannel`](../avcaptureaudiochannel.md) — An object that monitors average and peak power levels for an audio channel in a capture connection.
