---
title: "CTFontManagerRegisterGraphicsFont(_:_:)"
path: /documentation/coretext/ctfontmanagerregistergraphicsfont(_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontmanagerregistergraphicsfont(_:_:)
kind: func
module: Core Text
platforms: "iOS 4.1+ (deprecated 18.0), iPadOS 4.1+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.8+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0), watchOS 2.0+ (deprecated 11.0)"
---

# CTFontManagerRegisterGraphicsFont(_:_:)

*Function*

Registers the specified graphics font with the font manager.

**Availability:** iOS 4.1+ (deprecated 18.0), iPadOS 4.1+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.8+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0), watchOS 2.0+ (deprecated 11.0)

```swift
func CTFontManagerRegisterGraphicsFont(_ font: CGFont, _ error: UnsafeMutablePointer<Unmanaged<CFError>?>?) -> Bool
```

## Parameters

- `font`: The graphics font to be registered.
- `error`: Returns by indirection an error object in the case of failed registration.

## Return Value

`true` if registration of the font was successful, otherwise `false`.

## Discussion

Registered fonts are discoverable through font descriptor matching. Any attempt to register a font that is either already registered or contains the same Postscript of an already registered font will fail. This behavior is useful for fonts that may be embedded in documents or constructed in memory. A graphics font is obtained by calling [`init(_:)`](../coregraphics/cgfont/init(__)-9aour~71ddd8.md). Fonts that are backed by files should be registered using [`CTFontManagerRegisterFontsForURL(_:_:_:)`](ctfontmanagerregisterfontsforurl(______)~a47a9f.md).

## See Also

### Related Documentation

- [`CTFontManagerUnregisterGraphicsFont(_:_:)`](ctfontmanagerunregistergraphicsfont(____)~46cdc5.md) — Unregisters the specified graphics font with the font manager. *(deprecated)*

### Functions

- [`CTFontDescriptorMatchFontDescriptorsWithProgressHandler(_:_:_:)`](ctfontdescriptormatchfontdescriptorswithprogresshandler(______)~b40d19.md) — Matches font descriptors and tracks progress with a progress handler.
- [`CTFontManagerCompareFontFamilyNames(_:_:_:)`](ctfontmanagercomparefontfamilynames(______)~103ca3.md) — A comparator function to compare font family names and sort them according to Apple guidelines.
- [`CTFontManagerCopyAvailableFontFamilyNames()`](ctfontmanagercopyavailablefontfamilynames().md) — Returns an array of visible font family names sorted for user interface display.
- [`CTFontManagerCopyAvailableFontURLs()`](ctfontmanagercopyavailablefonturls().md) — Returns an array of font URLs.
- [`CTFontManagerCopyAvailablePostScriptNames()`](ctfontmanagercopyavailablepostscriptnames().md) — Returns an array of unique PostScript font names for the fonts.
- [`CTFontManagerCreateFontDescriptorFromData(_:)`](ctfontmanagercreatefontdescriptorfromdata(__)~293121.md) — Creates a font descriptor representing the font in the supplied data.
- [`CTFontManagerCreateFontDescriptorsFromURL(_:)`](ctfontmanagercreatefontdescriptorsfromurl(__)~6d5ea9.md) — Returns an array of font descriptors representing each of the fonts in the specified URL.
- [`CTFontManagerCreateFontRequestRunLoopSource(_:_:)`](ctfontmanagercreatefontrequestrunloopsource(____)~5a5ee6.md) — Creates a reference to a run loop source used to convey font requests from the Font Manager. *(deprecated)*
- [`CTFontManagerEnableFontDescriptors(_:_:)`](ctfontmanagerenablefontdescriptors(____)~8cc392.md) — Enables or disables the matching font descriptors for font descriptor matching.
- [`CTFontManagerGetAutoActivationSetting(_:)`](ctfontmanagergetautoactivationsetting(__)~391b1a.md) — Gets the auto-activation setting for the specified bundle identifier.
- [`CTFontManagerGetScopeForURL(_:)`](ctfontmanagergetscopeforurl(__)~ed3e1f.md) — Returns the registration scope of the specified URL.
- [`CTFontManagerIsSupportedFont(_:)`](ctfontmanagerissupportedfont(__)~df3e4a.md) — Determines whether a file is in a supported font format.
- [`CTFontManagerRegisterFontsForURL(_:_:_:)`](ctfontmanagerregisterfontsforurl(______)~a47a9f.md) — Registers fonts from the specified font URL with the Font Manager. Registered fonts are discoverable through font descriptor matching.
- [`CTFontManagerRegisterFontsForURLs(_:_:_:)`](ctfontmanagerregisterfontsforurls(______)~263ac4.md) — Registers fonts from the specified array of font URLs with the Font Manager. Registered fonts are discoverable through font descriptor matching. *(deprecated)*
- [`CTFontManagerSetAutoActivationSetting(_:_:)`](ctfontmanagersetautoactivationsetting(____)~58dac9.md) — Sets the auto-activation setting for the specified bundle identifier.
