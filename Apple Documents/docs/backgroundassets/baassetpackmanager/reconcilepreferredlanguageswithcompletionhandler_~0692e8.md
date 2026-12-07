---
title: "reconcilePreferredLanguagesWithCompletionHandler:"
path: /documentation/backgroundassets/baassetpackmanager/reconcilepreferredlanguageswithcompletionhandler:
url: https://developer.apple.com/documentation/backgroundassets/baassetpackmanager/reconcilepreferredlanguageswithcompletionhandler:
kind: method
module: Background Assets
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# reconcilePreferredLanguagesWithCompletionHandler:

*Instance Method*

Reconciles the set of locally available asset packs with the current preferred languages.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```occ
- (void) reconcilePreferredLanguagesWithCompletionHandler:(void (^)(NSError *error)) completionHandler;
```

## Parameters

- `completionHandler`: A block that’s called when the the system has successfully reconciled the set of locally available asset packs with the user’s preferred languages or that receives an error if one occurs.

## Mentioned in

- [Reducing download and storage demands with localized asset packs](../reducing-download-and-storage-demands-with-localized-asset-packs.md)

## Discussion

This method downloads any missing localized asset packs, waits for those downloads to finish, and removes any unneeded ones. If you’ve overridden the preferred languages by setting [`resolvedLanguage`](resolvedlanguage.md), then this method respects that selection. Don’t use this method if your application offers split-language functionality; instead, handle the reconciliation manually.

## See Also

### Inspecting language support

- [`getLocallyAvailableLanguagesWithCompletionHandler:`](getlocallyavailablelanguageswithcompletionhandler_~e4e73d.md) — Gets the languages used by asset packs that are localized and are available locally.
- [`resolvedLanguage`](resolvedlanguage.md) — The language asset packs that are localized for which the system automatically makes available locally, represented as a BCP-47 identifier.
