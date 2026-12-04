---
title: "CTFontDescriptorMatchingState.willBeginQuerying"
path: /documentation/coretext/ctfontdescriptormatchingstate/willbeginquerying
url: https://developer.apple.com/documentation/coretext/ctfontdescriptormatchingstate/willbeginquerying
kind: case
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFontDescriptorMatchingState.willBeginQuerying

*Case*

A state that indicates communication with the server is about to begin.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case willBeginQuerying
```

## Discussion

This state is skipped if unnecessary.

## See Also

### Constants

- [`CTFontDescriptorMatchingState.didBegin`](didbegin.md) — A state that indicates matching is about to begin.
- [`CTFontDescriptorMatchingState.didFinish`](didfinish.md) — A state that indicates matching is done.
- [`CTFontDescriptorMatchingState.stalled`](stalled.md) — A state that indicates that matching is stalled, such as while waiting for a server response.
- [`CTFontDescriptorMatchingState.willBeginDownloading`](willbegindownloading.md) — A state that indicates downloading is about to begin.
- [`CTFontDescriptorMatchingState.downloading`](downloading.md) — A state that indicates downloading is in progress.
- [`CTFontDescriptorMatchingState.didFinishDownloading`](didfinishdownloading.md) — A state that indicates downloading is done.
- [`CTFontDescriptorMatchingState.didMatch`](didmatch.md) — A state that indicates the font descriptor match is successful.
- [`CTFontDescriptorMatchingState.didFailWithError`](didfailwitherror.md) — A state that indicates an error.
