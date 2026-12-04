---
title: "IKFilterBrowserFilterDoubleClick"
path: /documentation/foundation/nsnotification/name-swift.struct/ikfilterbrowserfilterdoubleclick
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/ikfilterbrowserfilterdoubleclick
kind: property
module: Foundation
platforms: "macOS 10.0+"
---

# IKFilterBrowserFilterDoubleClick

*Type Property*

Posted when the user double-clicks a filter in the filter browser.

**Availability:** macOS 10.0+

```swift
static let IKFilterBrowserFilterDoubleClick: NSNotification.Name
```

## Discussion

The name of the selected filter is send as the object in the notification.

## See Also

### Quartz

- [`IKFilterBrowserFilterSelected`](ikfilterbrowserfilterselected.md) — Posted when the user clicks a filter name in the filter browser.
- [`IKFilterBrowserWillPreviewFilter`](ikfilterbrowserwillpreviewfilter.md) — Posted before showing a filter preview, allowing an application to set the parameters of a filter.
- [`quartzFilterManagerDidAddFilter`](quartzfiltermanagerdidaddfilter.md)
- [`quartzFilterManagerDidModifyFilter`](quartzfiltermanagerdidmodifyfilter.md)
- [`quartzFilterManagerDidRemoveFilter`](quartzfiltermanagerdidremovefilter.md)
- [`quartzFilterManagerDidSelectFilter`](quartzfiltermanagerdidselectfilter.md)
- [`QCCompositionPickerPanelDidSelectComposition`](qccompositionpickerpaneldidselectcomposition.md) — Posted when the user chooses a composition. *(deprecated)*
- [`QCCompositionPickerViewDidSelectComposition`](qccompositionpickerviewdidselectcomposition.md) — Posted when the user selects a composition in the picker view. *(deprecated)*
- [`QCCompositionRepositoryDidUpdate`](qccompositionrepositorydidupdate.md) — Posted whenever the list of compositions in the composition repository is updated. *(deprecated)*
- [`QCViewDidStartRendering`](qcviewdidstartrendering.md) — Posted when the view starts rendering. *(deprecated)*
- [`QCViewDidStopRendering`](qcviewdidstoprendering.md) — Posted when the view stops rendering. *(deprecated)*
