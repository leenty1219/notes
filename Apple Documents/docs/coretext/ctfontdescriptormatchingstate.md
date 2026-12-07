---
title: "CTFontDescriptorMatchingState"
path: /documentation/coretext/ctfontdescriptormatchingstate
url: https://developer.apple.com/documentation/coretext/ctfontdescriptormatchingstate
kind: enum
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFontDescriptorMatchingState

*Enumeration*

Constants that track the progress of font descriptor matching.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CTFontDescriptorMatchingState
```

## Topics

### Constants

- [`CTFontDescriptorMatchingState.didBegin`](ctfontdescriptormatchingstate/didbegin.md) — A state that indicates matching is about to begin.
- [`CTFontDescriptorMatchingState.didFinish`](ctfontdescriptormatchingstate/didfinish.md) — A state that indicates matching is done.
- [`CTFontDescriptorMatchingState.willBeginQuerying`](ctfontdescriptormatchingstate/willbeginquerying.md) — A state that indicates communication with the server is about to begin.
- [`CTFontDescriptorMatchingState.stalled`](ctfontdescriptormatchingstate/stalled.md) — A state that indicates that matching is stalled, such as while waiting for a server response.
- [`CTFontDescriptorMatchingState.willBeginDownloading`](ctfontdescriptormatchingstate/willbegindownloading.md) — A state that indicates downloading is about to begin.
- [`CTFontDescriptorMatchingState.downloading`](ctfontdescriptormatchingstate/downloading.md) — A state that indicates downloading is in progress.
- [`CTFontDescriptorMatchingState.didFinishDownloading`](ctfontdescriptormatchingstate/didfinishdownloading.md) — A state that indicates downloading is done.
- [`CTFontDescriptorMatchingState.didMatch`](ctfontdescriptormatchingstate/didmatch.md) — A state that indicates the font descriptor match is successful.
- [`CTFontDescriptorMatchingState.didFailWithError`](ctfontdescriptormatchingstate/didfailwitherror.md) — A state that indicates an error.

### Initializers

- [`init(rawValue:)`](ctfontdescriptormatchingstate/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Enumerations

- [`CTFontManagerAutoActivationSetting`](ctfontmanagerautoactivationsetting.md) — Sets the auto-activation for the specified bundle identifier.
- [`CTFontManagerError`](ctfontmanagererror.md) — Errors that prevent unregistration of fonts for a specified font file URL.
- [`CTFontManagerScope`](ctfontmanagerscope.md) — Constants that define the scope for font registration.
- [`CTLineBoundsOptions`](ctlineboundsoptions.md) — Options for getting the bounds of a line of text.
- [`CTRubyAlignment`](ctrubyalignment.md) — Constants that specify how to align the ruby text and the base text relative to each other when they have different lengths.
- [`CTRubyOverhang`](ctrubyoverhang.md) — Constants that specify whether, and on which side, ruby text can overhang adjacent text if it’s wider than the base text.
- [`CTRubyPosition`](ctrubyposition.md) — Constants that specify the position of the ruby text relative to to the base text.
