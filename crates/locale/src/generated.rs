use crate::Locale;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[rustfmt::skip]
pub enum Label {
    Back,
    BottomSheetCollapseDescription,
    BottomSheetDismissDescription,
    BottomSheetDragHandleDescription,
    BottomSheetExpandDescription,
    BottomSheetPaneTitle,
    ButtonGroupMoreOptions,
    Cancel,
    CloseDrawer,
    CloseSheet,
    Copy,
    Cut,
    DateInputHeadline,
    DateInputHeadlineDescription,
    DateInputInvalidForPattern,
    DateInputInvalidNotAllowed,
    DateInputInvalidYearRange,
    DateInputLabel,
    DateInputNoInputDescription,
    DateInputTitle,
    DatePickerHeadline,
    DatePickerHeadlineDescription,
    DatePickerNavigateToYearDescription,
    DatePickerNoSelectionDescription,
    DatePickerScrollToEarlierYears,
    DatePickerScrollToLaterYears,
    DatePickerSwitchToCalendarMode,
    DatePickerSwitchToDaySelection,
    DatePickerSwitchToInputMode,
    DatePickerSwitchToNextMonth,
    DatePickerSwitchToPreviousMonth,
    DatePickerSwitchToYearSelection,
    DatePickerTitle,
    DatePickerTodayDescription,
    DatePickerYearPickerPaneTitle,
    DateRangeInputInvalidRangeInput,
    DateRangeInputTitle,
    DateRangePickerDayInRange,
    DateRangePickerEndHeadline,
    DateRangePickerScrollToNextMonth,
    DateRangePickerScrollToPreviousMonth,
    DateRangePickerStartHeadline,
    DateRangePickerTitle,
    DefaultErrorMessage,
    Dialog,
    DropdownMenu,
    DropdownMenuCollapsed,
    DropdownMenuExpanded,
    DropdownMenuToggle,
    FloatingToolbarCollapse,
    FloatingToolbarExpand,
    FloatingToolbarMoreOptions,
    InProgress,
    Indeterminate,
    NavigationMenu,
    NotSelected,
    Ok,
    PaneCollapse,
    PaneCollapsed,
    PaneDragHandle,
    PaneExpand,
    PaneExpandPartially,
    PaneExpanded,
    PanePartiallyExpanded,
    Paste,
    RangeEnd,
    RangeStart,
    SearchBarSearch,
    SelectAll,
    Selected,
    SnackbarDismiss,
    SnackbarPaneTitle,
    StateEmpty,
    StateOff,
    StateOn,
    SuggestionsAvailable,
    TemplatePercent,
    TimeInputDialogTitle,
    TimePickerAm,
    TimePickerDialogTitle,
    TimePickerHour,
    TimePickerHour24hSuffix,
    TimePickerHourError,
    TimePickerHourError24h,
    TimePickerHourSelection,
    TimePickerHourSuffix,
    TimePickerHourTextField,
    TimePickerMinute,
    TimePickerMinuteError,
    TimePickerMinuteSelection,
    TimePickerMinuteSuffix,
    TimePickerMinuteTextField,
    TimePickerPeriodToggleDescription,
    TimePickerPm,
    TimePickerToggleKeyboard,
    TimePickerToggleScroll,
    TimePickerToggleTouch,
    TimeScrollDialogTitle,
    TooltipLongPressLabel,
    TooltipPaneDescription,
    WideNavigationRailCloseRail,
    WideNavigationRailPaneTitle,
}

#[rustfmt::skip]
pub static EN: Locale = Locale::read(include_str!("../languages/en.txt"));

#[rustfmt::skip]
pub static AF: Locale = Locale::read(include_str!("../languages/af.txt"));

#[rustfmt::skip]
pub static AM: Locale = Locale::read(include_str!("../languages/am.txt"));

#[rustfmt::skip]
pub static AR: Locale = Locale::read(include_str!("../languages/ar.txt"));

#[rustfmt::skip]
pub static AS: Locale = Locale::read(include_str!("../languages/as.txt"));

#[rustfmt::skip]
pub static AZ: Locale = Locale::read(include_str!("../languages/az.txt"));

#[rustfmt::skip]
pub static SR_LATN: Locale = Locale::read(include_str!("../languages/sr-Latn.txt"));

#[rustfmt::skip]
pub static BE: Locale = Locale::read(include_str!("../languages/be.txt"));

#[rustfmt::skip]
pub static BG: Locale = Locale::read(include_str!("../languages/bg.txt"));

#[rustfmt::skip]
pub static BN: Locale = Locale::read(include_str!("../languages/bn.txt"));

#[rustfmt::skip]
pub static BS: Locale = Locale::read(include_str!("../languages/bs.txt"));

#[rustfmt::skip]
pub static CA: Locale = Locale::read(include_str!("../languages/ca.txt"));

#[rustfmt::skip]
pub static CS: Locale = Locale::read(include_str!("../languages/cs.txt"));

#[rustfmt::skip]
pub static DA: Locale = Locale::read(include_str!("../languages/da.txt"));

#[rustfmt::skip]
pub static DE: Locale = Locale::read(include_str!("../languages/de.txt"));

#[rustfmt::skip]
pub static EL: Locale = Locale::read(include_str!("../languages/el.txt"));

#[rustfmt::skip]
pub static EN_AU: Locale = Locale::read(include_str!("../languages/en-AU.txt"));

#[rustfmt::skip]
pub static EN_CA: Locale = Locale::read(include_str!("../languages/en-CA.txt"));

#[rustfmt::skip]
pub static EN_GB: Locale = Locale::read(include_str!("../languages/en-GB.txt"));

#[rustfmt::skip]
pub static EN_IN: Locale = Locale::read(include_str!("../languages/en-IN.txt"));

#[rustfmt::skip]
pub static ES: Locale = Locale::read(include_str!("../languages/es.txt"));

#[rustfmt::skip]
pub static ES_US: Locale = Locale::read(include_str!("../languages/es-US.txt"));

#[rustfmt::skip]
pub static ET: Locale = Locale::read(include_str!("../languages/et.txt"));

#[rustfmt::skip]
pub static EU: Locale = Locale::read(include_str!("../languages/eu.txt"));

#[rustfmt::skip]
pub static FA: Locale = Locale::read(include_str!("../languages/fa.txt"));

#[rustfmt::skip]
pub static FI: Locale = Locale::read(include_str!("../languages/fi.txt"));

#[rustfmt::skip]
pub static FR: Locale = Locale::read(include_str!("../languages/fr.txt"));

#[rustfmt::skip]
pub static FR_CA: Locale = Locale::read(include_str!("../languages/fr-CA.txt"));

#[rustfmt::skip]
pub static GL: Locale = Locale::read(include_str!("../languages/gl.txt"));

#[rustfmt::skip]
pub static GU: Locale = Locale::read(include_str!("../languages/gu.txt"));

#[rustfmt::skip]
pub static HI: Locale = Locale::read(include_str!("../languages/hi.txt"));

#[rustfmt::skip]
pub static HR: Locale = Locale::read(include_str!("../languages/hr.txt"));

#[rustfmt::skip]
pub static HU: Locale = Locale::read(include_str!("../languages/hu.txt"));

#[rustfmt::skip]
pub static HY: Locale = Locale::read(include_str!("../languages/hy.txt"));

#[rustfmt::skip]
pub static ID: Locale = Locale::read(include_str!("../languages/id.txt"));

#[rustfmt::skip]
pub static IS: Locale = Locale::read(include_str!("../languages/is.txt"));

#[rustfmt::skip]
pub static IT: Locale = Locale::read(include_str!("../languages/it.txt"));

#[rustfmt::skip]
pub static HE: Locale = Locale::read(include_str!("../languages/he.txt"));

#[rustfmt::skip]
pub static JA: Locale = Locale::read(include_str!("../languages/ja.txt"));

#[rustfmt::skip]
pub static KA: Locale = Locale::read(include_str!("../languages/ka.txt"));

#[rustfmt::skip]
pub static KK: Locale = Locale::read(include_str!("../languages/kk.txt"));

#[rustfmt::skip]
pub static KM: Locale = Locale::read(include_str!("../languages/km.txt"));

#[rustfmt::skip]
pub static KN: Locale = Locale::read(include_str!("../languages/kn.txt"));

#[rustfmt::skip]
pub static KO: Locale = Locale::read(include_str!("../languages/ko.txt"));

#[rustfmt::skip]
pub static KY: Locale = Locale::read(include_str!("../languages/ky.txt"));

#[rustfmt::skip]
pub static LO: Locale = Locale::read(include_str!("../languages/lo.txt"));

#[rustfmt::skip]
pub static LT: Locale = Locale::read(include_str!("../languages/lt.txt"));

#[rustfmt::skip]
pub static LV: Locale = Locale::read(include_str!("../languages/lv.txt"));

#[rustfmt::skip]
pub static MK: Locale = Locale::read(include_str!("../languages/mk.txt"));

#[rustfmt::skip]
pub static ML: Locale = Locale::read(include_str!("../languages/ml.txt"));

#[rustfmt::skip]
pub static MN: Locale = Locale::read(include_str!("../languages/mn.txt"));

#[rustfmt::skip]
pub static MR: Locale = Locale::read(include_str!("../languages/mr.txt"));

#[rustfmt::skip]
pub static MS: Locale = Locale::read(include_str!("../languages/ms.txt"));

#[rustfmt::skip]
pub static MY: Locale = Locale::read(include_str!("../languages/my.txt"));

#[rustfmt::skip]
pub static NO: Locale = Locale::read(include_str!("../languages/no.txt"));

#[rustfmt::skip]
pub static NE: Locale = Locale::read(include_str!("../languages/ne.txt"));

#[rustfmt::skip]
pub static NL: Locale = Locale::read(include_str!("../languages/nl.txt"));

#[rustfmt::skip]
pub static OR: Locale = Locale::read(include_str!("../languages/or.txt"));

#[rustfmt::skip]
pub static PA: Locale = Locale::read(include_str!("../languages/pa.txt"));

#[rustfmt::skip]
pub static PL: Locale = Locale::read(include_str!("../languages/pl.txt"));

#[rustfmt::skip]
pub static PT: Locale = Locale::read(include_str!("../languages/pt.txt"));

#[rustfmt::skip]
pub static PT_PT: Locale = Locale::read(include_str!("../languages/pt-PT.txt"));

#[rustfmt::skip]
pub static RO: Locale = Locale::read(include_str!("../languages/ro.txt"));

#[rustfmt::skip]
pub static RU: Locale = Locale::read(include_str!("../languages/ru.txt"));

#[rustfmt::skip]
pub static SI: Locale = Locale::read(include_str!("../languages/si.txt"));

#[rustfmt::skip]
pub static SK: Locale = Locale::read(include_str!("../languages/sk.txt"));

#[rustfmt::skip]
pub static SL: Locale = Locale::read(include_str!("../languages/sl.txt"));

#[rustfmt::skip]
pub static SQ: Locale = Locale::read(include_str!("../languages/sq.txt"));

#[rustfmt::skip]
pub static SR: Locale = Locale::read(include_str!("../languages/sr.txt"));

#[rustfmt::skip]
pub static SV: Locale = Locale::read(include_str!("../languages/sv.txt"));

#[rustfmt::skip]
pub static SW: Locale = Locale::read(include_str!("../languages/sw.txt"));

#[rustfmt::skip]
pub static TA: Locale = Locale::read(include_str!("../languages/ta.txt"));

#[rustfmt::skip]
pub static TE: Locale = Locale::read(include_str!("../languages/te.txt"));

#[rustfmt::skip]
pub static TH: Locale = Locale::read(include_str!("../languages/th.txt"));

#[rustfmt::skip]
pub static FIL: Locale = Locale::read(include_str!("../languages/fil.txt"));

#[rustfmt::skip]
pub static TR: Locale = Locale::read(include_str!("../languages/tr.txt"));

#[rustfmt::skip]
pub static UK: Locale = Locale::read(include_str!("../languages/uk.txt"));

#[rustfmt::skip]
pub static UR: Locale = Locale::read(include_str!("../languages/ur.txt"));

#[rustfmt::skip]
pub static UZ: Locale = Locale::read(include_str!("../languages/uz.txt"));

#[rustfmt::skip]
pub static VI: Locale = Locale::read(include_str!("../languages/vi.txt"));

#[rustfmt::skip]
pub static ZH: Locale = Locale::read(include_str!("../languages/zh.txt"));

#[rustfmt::skip]
pub static ZH_HANT_HK: Locale = Locale::read(include_str!("../languages/zh-Hant-HK.txt"));

#[rustfmt::skip]
pub static ZH_HANT: Locale = Locale::read(include_str!("../languages/zh-Hant.txt"));

#[rustfmt::skip]
pub static ZU: Locale = Locale::read(include_str!("../languages/zu.txt"));

pub(crate) const LABELS: usize = 102;

#[rustfmt::skip]
pub(crate) static LANGUAGES: [(&str, &str); 84] = [
    ("en", include_str!("../languages/en.txt")),
    ("af", include_str!("../languages/af.txt")),
    ("am", include_str!("../languages/am.txt")),
    ("ar", include_str!("../languages/ar.txt")),
    ("as", include_str!("../languages/as.txt")),
    ("az", include_str!("../languages/az.txt")),
    ("sr-Latn", include_str!("../languages/sr-Latn.txt")),
    ("be", include_str!("../languages/be.txt")),
    ("bg", include_str!("../languages/bg.txt")),
    ("bn", include_str!("../languages/bn.txt")),
    ("bs", include_str!("../languages/bs.txt")),
    ("ca", include_str!("../languages/ca.txt")),
    ("cs", include_str!("../languages/cs.txt")),
    ("da", include_str!("../languages/da.txt")),
    ("de", include_str!("../languages/de.txt")),
    ("el", include_str!("../languages/el.txt")),
    ("en-AU", include_str!("../languages/en-AU.txt")),
    ("en-CA", include_str!("../languages/en-CA.txt")),
    ("en-GB", include_str!("../languages/en-GB.txt")),
    ("en-IN", include_str!("../languages/en-IN.txt")),
    ("es", include_str!("../languages/es.txt")),
    ("es-US", include_str!("../languages/es-US.txt")),
    ("et", include_str!("../languages/et.txt")),
    ("eu", include_str!("../languages/eu.txt")),
    ("fa", include_str!("../languages/fa.txt")),
    ("fi", include_str!("../languages/fi.txt")),
    ("fr", include_str!("../languages/fr.txt")),
    ("fr-CA", include_str!("../languages/fr-CA.txt")),
    ("gl", include_str!("../languages/gl.txt")),
    ("gu", include_str!("../languages/gu.txt")),
    ("hi", include_str!("../languages/hi.txt")),
    ("hr", include_str!("../languages/hr.txt")),
    ("hu", include_str!("../languages/hu.txt")),
    ("hy", include_str!("../languages/hy.txt")),
    ("id", include_str!("../languages/id.txt")),
    ("is", include_str!("../languages/is.txt")),
    ("it", include_str!("../languages/it.txt")),
    ("he", include_str!("../languages/he.txt")),
    ("ja", include_str!("../languages/ja.txt")),
    ("ka", include_str!("../languages/ka.txt")),
    ("kk", include_str!("../languages/kk.txt")),
    ("km", include_str!("../languages/km.txt")),
    ("kn", include_str!("../languages/kn.txt")),
    ("ko", include_str!("../languages/ko.txt")),
    ("ky", include_str!("../languages/ky.txt")),
    ("lo", include_str!("../languages/lo.txt")),
    ("lt", include_str!("../languages/lt.txt")),
    ("lv", include_str!("../languages/lv.txt")),
    ("mk", include_str!("../languages/mk.txt")),
    ("ml", include_str!("../languages/ml.txt")),
    ("mn", include_str!("../languages/mn.txt")),
    ("mr", include_str!("../languages/mr.txt")),
    ("ms", include_str!("../languages/ms.txt")),
    ("my", include_str!("../languages/my.txt")),
    ("no", include_str!("../languages/no.txt")),
    ("ne", include_str!("../languages/ne.txt")),
    ("nl", include_str!("../languages/nl.txt")),
    ("or", include_str!("../languages/or.txt")),
    ("pa", include_str!("../languages/pa.txt")),
    ("pl", include_str!("../languages/pl.txt")),
    ("pt", include_str!("../languages/pt.txt")),
    ("pt-PT", include_str!("../languages/pt-PT.txt")),
    ("ro", include_str!("../languages/ro.txt")),
    ("ru", include_str!("../languages/ru.txt")),
    ("si", include_str!("../languages/si.txt")),
    ("sk", include_str!("../languages/sk.txt")),
    ("sl", include_str!("../languages/sl.txt")),
    ("sq", include_str!("../languages/sq.txt")),
    ("sr", include_str!("../languages/sr.txt")),
    ("sv", include_str!("../languages/sv.txt")),
    ("sw", include_str!("../languages/sw.txt")),
    ("ta", include_str!("../languages/ta.txt")),
    ("te", include_str!("../languages/te.txt")),
    ("th", include_str!("../languages/th.txt")),
    ("fil", include_str!("../languages/fil.txt")),
    ("tr", include_str!("../languages/tr.txt")),
    ("uk", include_str!("../languages/uk.txt")),
    ("ur", include_str!("../languages/ur.txt")),
    ("uz", include_str!("../languages/uz.txt")),
    ("vi", include_str!("../languages/vi.txt")),
    ("zh", include_str!("../languages/zh.txt")),
    ("zh-Hant-HK", include_str!("../languages/zh-Hant-HK.txt")),
    ("zh-Hant", include_str!("../languages/zh-Hant.txt")),
    ("zu", include_str!("../languages/zu.txt")),
];
