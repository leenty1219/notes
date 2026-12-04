---
title: "CTFontManagerCreateFontDescriptorFromData(_:)"
path: /documentation/coretext/ctfontmanagercreatefontdescriptorfromdata(_:)
url: https://developer.apple.com/documentation/coretext/ctfontmanagercreatefontdescriptorfromdata(_:)
kind: func
module: Core Text
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontManagerCreateFontDescriptorFromData(_:)

*Function*

Creates a font descriptor representing the font in the supplied data.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontManagerCreateFontDescriptorFromData(_ data: CFData) -> CTFontDescriptor?
```

## Parameters

- `data`: The font data.

## Return Value

A font descriptor created from the data or `NULL` if it is not a valid font.

## Discussion

If the data contains a font collection (TTC or OTC), only the first font in the collection will be returned. Use [`CTFontManagerCreateFontDescriptorsFromData(_:)`](ctfontmanagercreatefontdescriptorsfromdata(__)~823b10.md) in that case.

> **Note**
>
>  The font descriptor returned by this function is not available through font descriptor matching. As a result, you can’t directly look for the font by name with functions like [`CTFontCreateWithName(_:_:_:)`](ctfontcreatewithname(______)~ac9c62.md). If you wish to make the font available for name matching, use [`CTFontManagerRegisterFontURLs(_:_:_:_:)`](ctfontmanagerregisterfonturls(________)~703ca6.md) instead.

## See Also

### Related Documentation

- [`CTFontManagerCreateFontDescriptorsFromData(_:)`](ctfontmanagercreatefontdescriptorsfromdata(__)~823b10.md) — Creates an array of font descriptors for the fonts in the supplied data.
- [`CTFontManagerRegisterFontURLs(_:_:_:_:)`](ctfontmanagerregisterfonturls(________)~703ca6.md) — Registers fonts from the specified font URLs with the font manager.

### Functions

- [`CTFontDescriptorMatchFontDescriptorsWithProgressHandler(_:_:_:)`](ctfontdescriptormatchfontdescriptorswithprogresshandler(______)~b40d19.md) — Matches font descriptors and tracks progress with a progress handler.
- [`CTFontManagerCompareFontFamilyNames(_:_:_:)`](ctfontmanagercomparefontfamilynames(______)~103ca3.md) — A comparator function to compare font family names and sort them according to Apple guidelines.
- [`CTFontManagerCopyAvailableFontFamilyNames()`](ctfontmanagercopyavailablefontfamilynames().md) — Returns an array of visible font family names sorted for user interface display.
- [`CTFontManagerCopyAvailableFontURLs()`](ctfontmanagercopyavailablefonturls().md) — Returns an array of font URLs.
- [`CTFontManagerCopyAvailablePostScriptNames()`](ctfontmanagercopyavailablepostscriptnames().md) — Returns an array of unique PostScript font names for the fonts.
- [`CTFontManagerCreateFontDescriptorsFromURL(_:)`](ctfontmanagercreatefontdescriptorsfromurl(__)~6d5ea9.md) — Returns an array of font descriptors representing each of the fonts in the specified URL.
- [`CTFontManagerCreateFontRequestRunLoopSource(_:_:)`](ctfontmanagercreatefontrequestrunloopsource(____)~5a5ee6.md) — Creates a reference to a run loop source used to convey font requests from the Font Manager. *(deprecated)*
- [`CTFontManagerEnableFontDescriptors(_:_:)`](ctfontmanagerenablefontdescriptors(____)~8cc392.md) — Enables or disables the matching font descriptors for font descriptor matching.
- [`CTFontManagerGetAutoActivationSetting(_:)`](ctfontmanagergetautoactivationsetting(__)~391b1a.md) — Gets the auto-activation setting for the specified bundle identifier.
- [`CTFontManagerGetScopeForURL(_:)`](ctfontmanagergetscopeforurl(__)~ed3e1f.md) — Returns the registration scope of the specified URL.
- [`CTFontManagerIsSupportedFont(_:)`](ctfontmanagerissupportedfont(__)~df3e4a.md) — Determines whether a file is in a supported font format.
- [`CTFontManagerRegisterFontsForURL(_:_:_:)`](ctfontmanagerregisterfontsforurl(______)~a47a9f.md) — Registers fonts from the specified font URL with the Font Manager. Registered fonts are discoverable through font descriptor matching.
- [`CTFontManagerRegisterFontsForURLs(_:_:_:)`](ctfontmanagerregisterfontsforurls(______)~263ac4.md) — Registers fonts from the specified array of font URLs with the Font Manager. Registered fonts are discoverable through font descriptor matching. *(deprecated)*
- [`CTFontManagerRegisterGraphicsFont(_:_:)`](ctfontmanagerregistergraphicsfont(____)~3bd047.md) — Registers the specified graphics font with the font manager. *(deprecated)*
- [`CTFontManagerSetAutoActivationSetting(_:_:)`](ctfontmanagersetautoactivationsetting(____)~58dac9.md) — Sets the auto-activation setting for the specified bundle identifier.
