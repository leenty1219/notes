---
title: "playerViewController:didSelectExternalSubtitleOptionLanguage:"
path: /documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller:didselectexternalsubtitleoptionlanguage:
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller:didselectexternalsubtitleoptionlanguage:
kind: method
module: AVKit
platforms: "tvOS 9.0+"
---

# playerViewController:didSelectExternalSubtitleOptionLanguage:

*Instance Method*

Tells the delegate when the user selects a specific subtitle option.

**Availability:** tvOS 9.0+

```occ
- (void) playerViewController:(AVPlayerViewController *) playerViewController didSelectExternalSubtitleOptionLanguage:(NSString *) language;
```

## Parameters

- `playerViewController`: The player view controller.
- `language`: The IETF BCP 47 language code.

## Discussion

The framework calls this method only for external subtitle languages specified by the player item’s [`externalSubtitleOptionLanguages`](../../avfoundation/avplayeritem/externalsubtitleoptionlanguages.md) property. For all other options, the framework calls [`playerViewController(_:didSelect:in:)`](playerviewcontroller(__didselect_in_)~3fe67b.md) instead. The delegate is responsible for displaying the corresponding subtitles.

## See Also

### Responding to media selection

- [`playerViewController(_:didSelect:in:)`](playerviewcontroller(__didselect_in_)~3fe67b.md) — Tells the delegate when the user selects a media option from a media selection group.
