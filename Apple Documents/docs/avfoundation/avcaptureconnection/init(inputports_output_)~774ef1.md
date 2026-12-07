---
title: "init(inputPorts:output:)"
path: /documentation/avfoundation/avcaptureconnection/init(inputports:output:)
url: https://developer.apple.com/documentation/avfoundation/avcaptureconnection/init(inputports:output:)
kind: init
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 2.1+"
---

# init(inputPorts:output:)

*Initializer*

Creates a capture connection that represents a connection between multiple input ports and an output.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 2.1+

```swift
init(inputPorts ports: [AVCaptureInput.Port], output: AVCaptureOutput)
```

## Parameters

- `ports`: An array of [`AVCaptureInput.Port`](../avcaptureinput/port.md) instances that relate to [`AVCaptureInput`](../avcaptureinput.md) instances.
- `output`: An [`AVCaptureOutput`](../avcaptureoutput.md) instance.

## Return Value

A capture connection that represents a connection between `ports` and `output`.

## Discussion

You can add the connection this method returns to an [`AVCaptureSession`](../avcapturesession.md) instance with the [`addConnection(_:)`](../avcapturesession/addconnection(__)~583365.md) method.

The [`addInput(_:)`](../avcapturesession/addinput(__)~0334e7.md): or [`addOutput(_:)`](../avcapturesession/addoutput(__)~49346f.md) methods automatically form connections between all compatible inputs and outputs. You don’t need to manually create and add connections to the session unless you use the primitive [`addInputWithNoConnections(_:)`](../avcapturesession/addinputwithnoconnections(__)~6f0ea1.md) and [`addOutputWithNoConnections(_:)`](../avcapturesession/addoutputwithnoconnections(__)~c87c26.md) methods.

## See Also

### Creating a connection

- [`init(inputPort:videoPreviewLayer:)`](init(inputport_videopreviewlayer_)~d15fc7.md) — Creates a capture connection that represents a connection between an input port and a video preview layer.
