---
title: "changeFont:"
path: /documentation/objectivec/nsobject-swift.class/changefont:
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/changefont:
kind: method
module: Objective-C Runtime
platforms: "macOS 10.0+ (deprecated 11.0)"
---

# changeFont:

*Instance Method*

Informs responders of a font change.

**Availability:** macOS 10.0+ (deprecated 11.0)

```occ
- (void) changeFont:(id) sender;
```

## Parameters

- `sender`: The object that sent the message.

## Discussion

Generally this change is because the user changed the font either in the selection of a rich text field or in a whole plain text field. Any object that contains a font the user can change must respond to the [`changeFont:`](changefont_~5c821d.md) message by sending a [`convert(_:)`](../../appkit/nsfontmanager/convert(__)~c67ece.md) message back to `sender` (an NSFontManager object) for each font in the selection. For more information, see Responding to Font Changes.

Be aware that [`selectedFont`](../../appkit/nsfontmanager/selectedfont.md) at this point may return unpredictable results. The font in this property may not be the last font selected, or there may be multiple fonts selected at the time [`changeFont:`](changefont_~5c821d.md) is called. The use of [`selectedFont`](../../appkit/nsfontmanager/selectedfont.md) from within [`changeFont:`](changefont_~5c821d.md) is strongly discouraged.

## See Also

### Related Documentation

- [`convert(_:toFamily:)`](../../appkit/nsfontmanager/convert(__tofamily_)~ea2a4c.md) — Returns a font whose traits are as similar as possible to those of the given font except for the font family, which is changed to the given family.
- [`addFontTrait(_:)`](../../appkit/nsfontmanager/addfonttrait(__)~0ae83c.md) — Adds a trait to the font.
- [`convert(_:toSize:)`](../../appkit/nsfontmanager/convert(__tosize_)~140c45.md) — Returns a font object whose traits are the same as those of the given font, except for the size, which is changed to the given size.
- [`convert(_:toHaveTrait:)`](../../appkit/nsfontmanager/convert(__tohavetrait_)~215584.md) — Returns a new version of the font object containing a single additional trait.
- [`modifyFont(_:)`](../../appkit/nsfontmanager/modifyfont(__)~dd696c.md) — Modifies a trait of the font.
- [`convert(_:toNotHaveTrait:)`](../../appkit/nsfontmanager/convert(__tonothavetrait_)~c05837.md) — Returns a new version of a font object without the specified traits.
- [`modifyFontViaPanel(_:)`](../../appkit/nsfontmanager/modifyfontviapanel(__)~2e80f9.md) — Modifies a font trait using input from the Font panel.
- [`convertWeight(_:of:)`](../../appkit/nsfontmanager/convertweight(__of_)~82e36f.md) — Returns a font object whose weight is greater or lesser than that of the given font.
- [`convert(_:toFace:)`](../../appkit/nsfontmanager/convert(__toface_)~2ff573.md) — Returns a font whose traits are as similar as possible to those of the given font except for the typeface, which is changed to the given typeface.
- [`removeFontTrait(_:)`](../../appkit/nsfontmanager/removefonttrait(__)~836b67.md) — Removes a trait from the font.
