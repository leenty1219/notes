---
title: "IKFilterBrowserWillPreviewFilter"
path: /documentation/foundation/nsnotification/name-swift.struct/ikfilterbrowserwillpreviewfilter
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/ikfilterbrowserwillpreviewfilter
kind: property
module: Foundation
platforms: "macOS 10.0+"
---

# IKFilterBrowserWillPreviewFilter

*Type Property*

Posted before showing a filter preview, allowing an application to set the parameters of a filter.

**Availability:** macOS 10.0+

```swift
static let IKFilterBrowserWillPreviewFilter: NSNotification.Name
```

## Discussion

The selected filter is sent as the object in the notification.

## See Also

### Quartz

- [`IKFilterBrowserFilterDoubleClick`](ikfilterbrowserfilterdoubleclick.md) — Posted when the user double-clicks a filter in the filter browser.
- [`IKFilterBrowserFilterSelected`](ikfilterbrowserfilterselected.md) — Posted when the user clicks a filter name in the filter browser.
- [`quartzFilterManagerDidAddFilter`](quartzfiltermanagerdidaddfilter.md)
- [`quartzFilterManagerDidModifyFilter`](quartzfiltermanagerdidmodifyfilter.md)
- [`quartzFilterManagerDidRemoveFilter`](quartzfiltermanagerdidremovefilter.md)
- [`quartzFilterManagerDidSelectFilter`](quartzfiltermanagerdidselectfilter.md)
- [`QCCompositionPickerPanelDidSelectComposition`](qccompositionpickerpaneldidselectcomposition.md) — Posted when the user chooses a composition. *(deprecated)*
- [`QCCompositionPickerViewDidSelectComposition`](qccompositionpickerviewdidselectcomposition.md) — Posted when the user selects a composition in the picker view. *(deprecated)*
- [`QCCompositionRepositoryDidUpdate`](qccompositionrepositorydidupdate.md) — Posted whenever the list of compositions in the composition repository is updated. *(deprecated)*
- [`QCViewDidStartRendering`](qcviewdidstartrendering.md) — Posted when the view starts rendering. *(deprecated)*
- [`QCViewDidStopRendering`](qcviewdidstoprendering.md) — Posted when the view stops rendering. *(deprecated)*
