---
title: "CTFontManagerError"
path: /documentation/coretext/ctfontmanagererror
url: https://developer.apple.com/documentation/coretext/ctfontmanagererror
kind: enum
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFontManagerError

*Enumeration*

Errors that prevent unregistration of fonts for a specified font file URL.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CTFontManagerError
```

## Topics

### Constants

- [`CTFontManagerError.fileNotFound`](ctfontmanagererror/filenotfound.md) — An error that indicates the file doesn’t exist at the specified URL.
- [`CTFontManagerError.insufficientPermissions`](ctfontmanagererror/insufficientpermissions.md) — An error that indicates insufficient permissions to access the file.
- [`CTFontManagerError.unrecognizedFormat`](ctfontmanagererror/unrecognizedformat.md) — An error that indicates the file’s format is unrecognized or unsupported.
- [`CTFontManagerError.invalidFontData`](ctfontmanagererror/invalidfontdata.md) — An error that indicates the file contains invalid font data that could cause system problems.
- [`CTFontManagerError.alreadyRegistered`](ctfontmanagererror/alreadyregistered.md) — An error that indicates the file is already registered in the specified scope.
- [`CTFontManagerError.exceededResourceLimit`](ctfontmanagererror/exceededresourcelimit.md) — An error that indicates an operation failure due to a system limitation.
- [`CTFontManagerError.assetNotFound`](ctfontmanagererror/assetnotfound.md) — An error that indicates the asset isn’t found.
- [`CTFontManagerError.notRegistered`](ctfontmanagererror/notregistered.md) — An error that indicates the file isn’t registered in the specified scope.
- [`CTFontManagerError.inUse`](ctfontmanagererror/inuse.md) — An error that indicates the font file is actively in use and can’t be unregistered.
- [`CTFontManagerError.systemRequired`](ctfontmanagererror/systemrequired.md) — An error that indicates the file is required by the system and can’t be unregistered.
- [`CTFontManagerError.registrationFailed`](ctfontmanagererror/registrationfailed.md) — An error that indicates the file can’t be processed due to an unexpected FontProvider error.
- [`CTFontManagerError.missingEntitlement`](ctfontmanagererror/missingentitlement.md) — An error that indicates the file can’t be processed because the provider doesn’t have a necessary entitlement.
- [`CTFontManagerError.insufficientInfo`](ctfontmanagererror/insufficientinfo.md) — An error that indicates the font descriptor doesn’t have the necessary information to specify a font file.
- [`CTFontManagerError.cancelledByUser`](ctfontmanagererror/cancelledbyuser.md) — An error that indicates the user cancelled the operation.
- [`CTFontManagerError.duplicatedName`](ctfontmanagererror/duplicatedname.md) — An error that indicates the file can’t register because of a duplicate font name.
- [`CTFontManagerError.invalidFilePath`](ctfontmanagererror/invalidfilepath.md) — An error that indicates the file isn’t in an allowed location, which must be either in the app’s bundle or an on-demand resource.
- [`CTFontManagerError.unsupportedScope`](ctfontmanagererror/unsupportedscope.md) — An error that indicates the specified scope isn’t supported.

### Initializers

- [`init(rawValue:)`](ctfontmanagererror/init(rawvalue_)~856649.md)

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
- [`CTFontManagerScope`](ctfontmanagerscope.md) — Constants that define the scope for font registration.
- [`CTLineBoundsOptions`](ctlineboundsoptions.md) — Options for getting the bounds of a line of text.
- [`CTRubyAlignment`](ctrubyalignment.md) — Constants that specify how to align the ruby text and the base text relative to each other when they have different lengths.
- [`CTRubyOverhang`](ctrubyoverhang.md) — Constants that specify whether, and on which side, ruby text can overhang adjacent text if it’s wider than the base text.
- [`CTRubyPosition`](ctrubyposition.md) — Constants that specify the position of the ruby text relative to to the base text.
