---
title: "icon"
path: /documentation/avfaudio/avaudiounitcomponent/icon
url: https://developer.apple.com/documentation/avfaudio/avaudiounitcomponent/icon
kind: property
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.11+, tvOS 16.0+, visionOS 1.0+"
---

# icon

*Instance Property*

An icon that represents the component.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.11+, tvOS 16.0+, visionOS 1.0+

```swift
var icon: UIImage? { get }
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

```swift
var icon: NSImage? { get }
```
*Platforms: macOS*

## See Also

### Getting Audio Unit component tags

- [`iconURL`](iconurl.md) — The URL of an icon that represents the audio unit component.
- [`localizedTypeName`](localizedtypename.md) — The localized type name of the component.
- [`allTagNames`](alltagnames.md) — An array of tag names for the audio unit component.
- [`userTagNames`](usertagnames.md) — An array of tags the user creates.
- [`AVAudioUnitComponent.TagsDidChangeMessage`](tagsdidchangemessage.md) — Type-safe notification message for audio unit component tag changes.
