---
title: "init(scope:element:dictionary:)"
path: /documentation/avfaudio/avaupresetevent/init(scope:element:dictionary:)
url: https://developer.apple.com/documentation/avfaudio/avaupresetevent/init(scope:element:dictionary:)
kind: init
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# init(scope:element:dictionary:)

*Initializer*

Creates an event with the scope, element, and dictionary for the preset.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
init(scope: UInt32, element: UInt32, dictionary presetDictionary: [AnyHashable : Any])
```

## Parameters

- `scope`: The audio unit scope.
- `element`: The element index in the scope.
- `presetDictionary`: The dictionary that contains the preset.

## Discussion

The system copies the dictionary you specify and isn’t editable once it creates the event. The `scope` parameter must be [`kAudioUnitScope_Global`](../../audiotoolbox/kaudiounitscope_global.md), and the element index should be `0`.
