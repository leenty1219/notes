---
title: "Core Text Functions"
path: /documentation/coretext/core-text-functions
url: https://developer.apple.com/documentation/coretext/core-text-functions
kind: collectionGroup
module: Core Text
---

# Core Text Functions

*API Collection*

## Topics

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
- [`CTFontManagerSetAutoActivationSetting(_:_:)`](ctfontmanagersetautoactivationsetting(____)~58dac9.md) — Sets the auto-activation setting for the specified bundle identifier.
- [`CTFontManagerUnregisterFontsForURL(_:_:_:)`](ctfontmanagerunregisterfontsforurl(______)~dbe409.md) — Unregisters fonts from the specified font URL with the Font Manager. Unregistered fonts are no longer discoverable through font descriptor matching.
- [`CTFontManagerUnregisterFontsForURLs(_:_:_:)`](ctfontmanagerunregisterfontsforurls(______)~0c8e03.md) — Unregisters fonts from the specified array of font URLs with the Font Manager. Unregistered fonts are no longer discoverable through font descriptor matching. *(deprecated)*
- [`CTFontManagerUnregisterGraphicsFont(_:_:)`](ctfontmanagerunregistergraphicsfont(____)~46cdc5.md) — Unregisters the specified graphics font with the font manager. *(deprecated)*
- [`CTFontManagerCopyRegisteredFontDescriptors(_:_:)`](ctfontmanagercopyregisteredfontdescriptors(____)~2214c0.md) — Retrieves the font descriptors that were registered with the font manager.
- [`CTFontManagerCreateFontDescriptorsFromData(_:)`](ctfontmanagercreatefontdescriptorsfromdata(__)~823b10.md) — Creates an array of font descriptors for the fonts in the supplied data.
- [`CTFontManagerRegisterFontDescriptors(_:_:_:_:)`](ctfontmanagerregisterfontdescriptors(________)~60a7c8.md) — Registers font descriptors with the font manager.
- [`CTFontManagerRegisterFontURLs(_:_:_:_:)`](ctfontmanagerregisterfonturls(________)~703ca6.md) — Registers fonts from the specified font URLs with the font manager.
- [`CTFontManagerRegisterFontsWithAssetNames(_:_:_:_:_:)`](ctfontmanagerregisterfontswithassetnames(__________)~415fe0.md) — Registers named font assets in the specified bundle with the font manager.
- [`CTFontManagerRequestFonts(_:_:)`](ctfontmanagerrequestfonts(____)~dabae3.md) — Resolves font descriptors specified on input.
- [`CTFontManagerUnregisterFontDescriptors(_:_:_:)`](ctfontmanagerunregisterfontdescriptors(______)~08d6f5.md) — Unregisters font descriptors with the font manager.
- [`CTFontManagerUnregisterFontURLs(_:_:_:)`](ctfontmanagerunregisterfonturls(______)~9232a4.md) — Unregisters fonts from the specified font URLs with the font manager.
- [`CTGetCoreTextVersion()`](ctgetcoretextversion().md) — Returns the version of the Core Text framework. *(deprecated)*
- [`CTRubyAnnotationCreate(_:_:_:_:)`](ctrubyannotationcreate(________)~df9e25.md) — Creates an immutable ruby annotation object.
- [`CTRubyAnnotationCreateCopy(_:)`](ctrubyannotationcreatecopy(__)~b4e358.md) — Creates an immutable copy of a ruby annotation object.
- [`CTRubyAnnotationCreateWithAttributes(_:_:_:_:_:)`](ctrubyannotationcreatewithattributes(__________)~b1e7ee.md) — Creates an immutable ruby annotation object with the specified attributes.
- [`CTRubyAnnotationGetAlignment(_:)`](ctrubyannotationgetalignment(__)~77c6dd.md) — Retrieves the alignment value of a ruby annotation object.
- [`CTRubyAnnotationGetOverhang(_:)`](ctrubyannotationgetoverhang(__)~f85929.md) — Retrieves the overhang value of a ruby annotation object.
- [`CTRubyAnnotationGetSizeFactor(_:)`](ctrubyannotationgetsizefactor(__)~2d84a4.md) — Retrieves the size factor of a ruby annotation object.
- [`CTRubyAnnotationGetTextForPosition(_:_:)`](ctrubyannotationgettextforposition(____)~f1844a.md) — Retrieves the ruby text for a particular position in a ruby annotation.
- [`CTRubyAnnotationGetTypeID()`](ctrubyannotationgettypeid().md) — Retrieves the type of the ruby annotation object.
- [`CTFontCopyNameForGlyph(_:_:)`](ctfontcopynameforglyph(____)~663419.md) — Retrieves the name for the specified glyph.
- [`CTFontDrawImageFromAdaptiveImageProviderAtPoint(_:_:_:_:)`](ctfontdrawimagefromadaptiveimageprovideratpoint(________)~72464d.md)
- [`CTFontGetTypographicBoundsForAdaptiveImageProvider(_:_:)`](ctfontgettypographicboundsforadaptiveimageprovider(____)~ed153d.md)
- [`CTFontHasTable(_:_:)`](ctfonthastable(____)~473006.md)

## See Also

### Reference

- [Styling Attributed Strings](styling-attributed-strings.md) — Attributes to which Core Text responds when placed in a `CFAttributedString` object.
- [Core Text Structures](core-text-structures.md)
- [Core Text Enumerations](core-text-enumerations.md)
- [Core Text Constants](core-text-constants.md)
- [Core Text Data Types](core-text-data-types.md)
- [SFNT Support](sfnt-support.md)
