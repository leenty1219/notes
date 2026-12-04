---
title: "CTFontManagerScope"
path: /documentation/coretext/ctfontmanagerscope
url: https://developer.apple.com/documentation/coretext/ctfontmanagerscope
kind: enum
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFontManagerScope

*Enumeration*

Constants that define the scope for font registration.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CTFontManagerScope
```

## Overview

On macOS, a user session refers to a login session. On iOS, a user session refers to the current booted session.

## Topics

### Constants

- [`CTFontManagerScope.none`](ctfontmanagerscope/none.md) — No scope is defined.
- [`CTFontManagerScope.process`](ctfontmanagerscope/process.md) — The font is available to the current process for the duration of the process unless directly unregistered.
- [`CTFontManagerScope.persistent`](ctfontmanagerscope/persistent.md) — The font is available to all processes for the current user session and will be available in subsequent sessions unless unregistered.
- [`CTFontManagerScope.session`](ctfontmanagerscope/session.md) — The font is available to the current user session but won’t be available in subsequent sessions.
- [`user`](ctfontmanagerscope/user.md) — The font is available to all processes for the current user session and will be available in subsequent sessions unless unregistered.

### Initializers

- [`init(rawValue:)`](ctfontmanagerscope/init(rawvalue_)~856649.md)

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

- [`CTFontDescriptorMatchingState`](ctfontdescriptormatchingstate.md) — Constants that track the progress of font descriptor matching.
- [`CTFontManagerAutoActivationSetting`](ctfontmanagerautoactivationsetting.md) — Sets the auto-activation for the specified bundle identifier.
- [`CTFontManagerError`](ctfontmanagererror.md) — Errors that prevent unregistration of fonts for a specified font file URL.
- [`CTLineBoundsOptions`](ctlineboundsoptions.md) — Options for getting the bounds of a line of text.
- [`CTRubyAlignment`](ctrubyalignment.md) — Constants that specify how to align the ruby text and the base text relative to each other when they have different lengths.
- [`CTRubyOverhang`](ctrubyoverhang.md) — Constants that specify whether, and on which side, ruby text can overhang adjacent text if it’s wider than the base text.
- [`CTRubyPosition`](ctrubyposition.md) — Constants that specify the position of the ruby text relative to to the base text.
