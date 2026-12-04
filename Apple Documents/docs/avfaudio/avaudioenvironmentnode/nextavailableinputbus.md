---
title: "nextAvailableInputBus"
path: /documentation/avfaudio/avaudioenvironmentnode/nextavailableinputbus
url: https://developer.apple.com/documentation/avfaudio/avaudioenvironmentnode/nextavailableinputbus
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# nextAvailableInputBus

*Instance Property*

An unused input bus.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var nextAvailableInputBus: AVAudioNodeBus { get }
```

## Discussion

This method finds and returns the first input bus that doesn’t have a connection with a node.
