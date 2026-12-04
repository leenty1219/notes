---
title: "AVAudioUnitComponentTagsDidChangeNotification"
path: /documentation/avfaudio/avaudiounitcomponenttagsdidchangenotification
url: https://developer.apple.com/documentation/avfaudio/avaudiounitcomponenttagsdidchangenotification
kind: var
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# AVAudioUnitComponentTagsDidChangeNotification

*Global Variable*

A notification that indicates when component tags change.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```occ
extern NSString * const AVAudioUnitComponentTagsDidChangeNotification;
```

## Discussion

The notification object contains the `AVAudioUnitComponent` object with the tags.

## See Also

### Getting Audio Unit component tags

- [`iconURL`](avaudiounitcomponent/iconurl.md) — The URL of an icon that represents the audio unit component.
- [`icon`](avaudiounitcomponent/icon.md) — An icon that represents the component.
- [`localizedTypeName`](avaudiounitcomponent/localizedtypename.md) — The localized type name of the component.
- [`allTagNames`](avaudiounitcomponent/alltagnames.md) — An array of tag names for the audio unit component.
- [`userTagNames`](avaudiounitcomponent/usertagnames.md) — An array of tags the user creates.
