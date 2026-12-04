---
title: "addOutputWithNoConnections(_:)"
path: /documentation/avfoundation/avcapturesession/addoutputwithnoconnections(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/addoutputwithnoconnections(_:)
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 2.1+"
---

# addOutputWithNoConnections(_:)

*Instance Method*

Adds a capture output to the session without forming any connections.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 2.1+

```swift
func addOutputWithNoConnections(_ output: AVCaptureOutput)
```

## Parameters

- `output`: The capture output to add to the session.

## Discussion

You can call this method while the session is running.

In most cases, use the [`addOutput(_:)`](addoutput(__)~49346f.md) method to add new outputs to a session. Call this method if you require fine-grained control over which inputs connect to which outputs.

## See Also

### Connecting inputs and outputs

- [`connections`](connections.md) — The connections between inputs and outputs that a capture session contains.
- [`addConnection(_:)`](addconnection(__)~583365.md) — Adds a connection to the capture session.
- [`canAddConnection(_:)`](canaddconnection(__)~ad46da.md) — Determines whether a you can add a connection to a capture session.
- [`addInputWithNoConnections(_:)`](addinputwithnoconnections(__)~6f0ea1.md) — Adds a capture input to a session without forming any connections.
- [`removeConnection(_:)`](removeconnection(__)~595a56.md) — Removes a capture connection from the session.
- [`AVCaptureAudioChannel`](../avcaptureaudiochannel.md) — An object that monitors average and peak power levels for an audio channel in a capture connection.
