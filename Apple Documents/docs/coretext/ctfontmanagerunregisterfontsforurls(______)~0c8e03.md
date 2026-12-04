---
title: "CTFontManagerUnregisterFontsForURLs(_:_:_:)"
path: /documentation/coretext/ctfontmanagerunregisterfontsforurls(_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontmanagerunregisterfontsforurls(_:_:_:)
kind: func
module: Core Text
platforms: "iOS 4.1+ (deprecated 13.0), iPadOS 4.1+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.6+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)"
---

# CTFontManagerUnregisterFontsForURLs(_:_:_:)

*Function*

Unregisters fonts from the specified array of font URLs with the Font Manager. Unregistered fonts are no longer discoverable through font descriptor matching.

**Availability:** iOS 4.1+ (deprecated 13.0), iPadOS 4.1+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.6+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)

```swift
func CTFontManagerUnregisterFontsForURLs(_ fontURLs: CFArray, _ scope: CTFontManagerScope, _ errors: UnsafeMutablePointer<Unmanaged<CFArray>?>?) -> Bool
```

## Parameters

- `fontURLs`: Array of font URLs.
- `scope`: Scope constant defining the availability and lifetime of the registration. See [`CTFontManagerScope`](ctfontmanagerscope.md) for values to pass for this parameter.
- `errors`: Pointer to an array of CFError objects which, in case of failed registration, contain error information. Each error contains a CFArray of font URLs corresponding to [`kCTFontManagerErrorFontURLsKey`](kctfontmanagererrorfonturlskey.md). These URLs represent the font files that caused the error and were not successfully registered. The array must be released by the caller. Can be `NULL`.

## Return Value

Returns `true` if unregistration of all font URLs was successful, otherwise `false`.

## See Also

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
- [`CTFontManagerRegisterGraphicsFont(_:_:)`](ctfontmanagerregistergraphicsfont(____)~3bd047.md) — Registers the specified graphics font with the font manager. *(deprecated)*
