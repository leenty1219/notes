---
title: "CTFontManagerCreateFontRequestRunLoopSource(_:_:)"
path: /documentation/coretext/ctfontmanagercreatefontrequestrunloopsource(_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontmanagercreatefontrequestrunloopsource(_:_:)
kind: func
module: Core Text
platforms: "macOS 10.6+ (deprecated 11.0)"
---

# CTFontManagerCreateFontRequestRunLoopSource(_:_:)

*Function*

Creates a reference to a run loop source used to convey font requests from the Font Manager.

**Availability:** macOS 10.6+ (deprecated 11.0)

```swift
func CTFontManagerCreateFontRequestRunLoopSource(_ sourceOrder: CFIndex, _ createMatchesCallback: @escaping (CFDictionary, pid_t) -> Unmanaged<CFArray>) -> CFRunLoopSource?
```

## Parameters

- `sourceOrder`: The order of the created run loop source.
- `createMatchesCallback`: A block to handle the font request.

## Return Value

A reference to a CFRunLoopSource object that should be added to the run loop. To stop receiving requests, invalidate this run loop source. Returns `NULL` on error, in the case of a duplicate `requestPortName`, or invalid context structure.

## See Also

### Functions

- [`CTFontDescriptorMatchFontDescriptorsWithProgressHandler(_:_:_:)`](ctfontdescriptormatchfontdescriptorswithprogresshandler(______)~b40d19.md) — Matches font descriptors and tracks progress with a progress handler.
- [`CTFontManagerCompareFontFamilyNames(_:_:_:)`](ctfontmanagercomparefontfamilynames(______)~103ca3.md) — A comparator function to compare font family names and sort them according to Apple guidelines.
- [`CTFontManagerCopyAvailableFontFamilyNames()`](ctfontmanagercopyavailablefontfamilynames().md) — Returns an array of visible font family names sorted for user interface display.
- [`CTFontManagerCopyAvailableFontURLs()`](ctfontmanagercopyavailablefonturls().md) — Returns an array of font URLs.
- [`CTFontManagerCopyAvailablePostScriptNames()`](ctfontmanagercopyavailablepostscriptnames().md) — Returns an array of unique PostScript font names for the fonts.
- [`CTFontManagerCreateFontDescriptorFromData(_:)`](ctfontmanagercreatefontdescriptorfromdata(__)~293121.md) — Creates a font descriptor representing the font in the supplied data.
- [`CTFontManagerCreateFontDescriptorsFromURL(_:)`](ctfontmanagercreatefontdescriptorsfromurl(__)~6d5ea9.md) — Returns an array of font descriptors representing each of the fonts in the specified URL.
- [`CTFontManagerEnableFontDescriptors(_:_:)`](ctfontmanagerenablefontdescriptors(____)~8cc392.md) — Enables or disables the matching font descriptors for font descriptor matching.
- [`CTFontManagerGetAutoActivationSetting(_:)`](ctfontmanagergetautoactivationsetting(__)~391b1a.md) — Gets the auto-activation setting for the specified bundle identifier.
- [`CTFontManagerGetScopeForURL(_:)`](ctfontmanagergetscopeforurl(__)~ed3e1f.md) — Returns the registration scope of the specified URL.
- [`CTFontManagerIsSupportedFont(_:)`](ctfontmanagerissupportedfont(__)~df3e4a.md) — Determines whether a file is in a supported font format.
- [`CTFontManagerRegisterFontsForURL(_:_:_:)`](ctfontmanagerregisterfontsforurl(______)~a47a9f.md) — Registers fonts from the specified font URL with the Font Manager. Registered fonts are discoverable through font descriptor matching.
- [`CTFontManagerRegisterFontsForURLs(_:_:_:)`](ctfontmanagerregisterfontsforurls(______)~263ac4.md) — Registers fonts from the specified array of font URLs with the Font Manager. Registered fonts are discoverable through font descriptor matching. *(deprecated)*
- [`CTFontManagerRegisterGraphicsFont(_:_:)`](ctfontmanagerregistergraphicsfont(____)~3bd047.md) — Registers the specified graphics font with the font manager. *(deprecated)*
- [`CTFontManagerSetAutoActivationSetting(_:_:)`](ctfontmanagersetautoactivationsetting(____)~58dac9.md) — Sets the auto-activation setting for the specified bundle identifier.
