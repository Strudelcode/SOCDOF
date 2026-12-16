//! Manual sections of the help portal, generated from `SOCDOF - TS/src/components/documents/DocumentationApp.tsx`.
//!
//! Each section carries the same blocks as the reference: headings, paragraphs, bullet lists,
//! tinted callouts and two-column cards. The block text lives in the catalogue, so all four
//! languages come from the same tables the reference uses.

use crate::documentation::{DocBlock, DocCard, DocRun, ManualSection};
use crate::documentation::{DocManualCategory, DocTone};
use crate::icons::Icon;

/// The manual of the reference, in its order.
pub const MANUAL_SECTIONS: &[ManualSection] = &[
    ManualSection {
        id: "quickstart",
        icon: Icon::Zap,
        filter: DocManualCategory::Fundamentals,
        label_key: "docs_m_quickstart_2",
        title_key: "docs_m_quickstart_1",
        summary_key: "docs_m_quickstart_3",
        blocks: &[
            DocBlock::Callout {
                tone: DocTone::Accent,
                title: &[DocRun {
                    key: "docs_m_quickstart_4",
                    bold: false,
                }],
                bodies: &[&[DocRun {
                    key: "docs_m_quickstart_5",
                    bold: false,
                }]],
                bullets: &[],
            },
            DocBlock::Heading(&[DocRun {
                key: "docs_m_quickstart_6",
                bold: false,
            }]),
            DocBlock::Bullets(&[
                &[
                    DocRun {
                        key: "docs_m_quickstart_7",
                        bold: true,
                    },
                    DocRun {
                        key: "docs_m_quickstart_8",
                        bold: false,
                    },
                    DocRun {
                        key: "docs_m_quickstart_9",
                        bold: true,
                    },
                    DocRun {
                        key: "docs_m_quickstart_10",
                        bold: false,
                    },
                ],
                &[
                    DocRun {
                        key: "docs_m_quickstart_11",
                        bold: true,
                    },
                    DocRun {
                        key: "docs_m_quickstart_12",
                        bold: false,
                    },
                ],
                &[
                    DocRun {
                        key: "docs_m_quickstart_13",
                        bold: true,
                    },
                    DocRun {
                        key: "docs_m_quickstart_14",
                        bold: false,
                    },
                ],
                &[
                    DocRun {
                        key: "docs_m_quickstart_15",
                        bold: true,
                    },
                    DocRun {
                        key: "docs_m_quickstart_16",
                        bold: false,
                    },
                ],
                &[
                    DocRun {
                        key: "docs_m_quickstart_17",
                        bold: true,
                    },
                    DocRun {
                        key: "docs_m_quickstart_18",
                        bold: false,
                    },
                ],
                &[
                    DocRun {
                        key: "docs_m_quickstart_19",
                        bold: true,
                    },
                    DocRun {
                        key: "docs_m_quickstart_20",
                        bold: false,
                    },
                ],
            ]),
            DocBlock::Callout {
                tone: DocTone::Success,
                title: &[],
                bodies: &[&[DocRun {
                    key: "docs_m_quickstart_21",
                    bold: false,
                }]],
                bullets: &[],
            },
        ],
    },
    ManualSection {
        id: "authentication",
        icon: Icon::Shield,
        filter: DocManualCategory::Tools,
        label_key: "docs_m_authentication_23",
        title_key: "docs_m_authentication_22",
        summary_key: "docs_m_authentication_24",
        blocks: &[
            DocBlock::Callout {
                tone: DocTone::Accent,
                title: &[DocRun {
                    key: "docs_m_authentication_25",
                    bold: false,
                }],
                bodies: &[&[DocRun {
                    key: "docs_m_authentication_26",
                    bold: false,
                }]],
                bullets: &[],
            },
            DocBlock::Heading(&[DocRun {
                key: "docs_m_authentication_27",
                bold: false,
            }]),
            DocBlock::Bullets(&[
                &[DocRun {
                    key: "docs_m_authentication_28",
                    bold: false,
                }],
                &[DocRun {
                    key: "docs_m_authentication_29",
                    bold: false,
                }],
                &[DocRun {
                    key: "docs_m_authentication_30",
                    bold: false,
                }],
                &[DocRun {
                    key: "docs_m_authentication_31",
                    bold: false,
                }],
                &[DocRun {
                    key: "docs_m_authentication_32",
                    bold: false,
                }],
                &[DocRun {
                    key: "docs_m_authentication_33",
                    bold: false,
                }],
                &[DocRun {
                    key: "docs_m_authentication_34",
                    bold: false,
                }],
                &[DocRun {
                    key: "docs_m_authentication_35",
                    bold: false,
                }],
                &[DocRun {
                    key: "docs_m_authentication_36",
                    bold: false,
                }],
            ]),
            DocBlock::Heading(&[DocRun {
                key: "docs_m_authentication_37",
                bold: false,
            }]),
            DocBlock::Bullets(&[
                &[DocRun {
                    key: "docs_m_authentication_38",
                    bold: false,
                }],
                &[DocRun {
                    key: "docs_m_authentication_39",
                    bold: false,
                }],
            ]),
            DocBlock::Heading(&[DocRun {
                key: "docs_m_authentication_40",
                bold: false,
            }]),
            DocBlock::Bullets(&[
                &[DocRun {
                    key: "docs_m_authentication_41",
                    bold: false,
                }],
                &[DocRun {
                    key: "docs_m_authentication_42",
                    bold: false,
                }],
                &[DocRun {
                    key: "docs_m_authentication_43",
                    bold: false,
                }],
                &[DocRun {
                    key: "docs_m_authentication_44",
                    bold: false,
                }],
            ]),
            DocBlock::Heading(&[DocRun {
                key: "docs_m_authentication_45",
                bold: false,
            }]),
            DocBlock::Bullets(&[
                &[DocRun {
                    key: "docs_m_authentication_46",
                    bold: false,
                }],
                &[DocRun {
                    key: "docs_m_authentication_47",
                    bold: false,
                }],
                &[DocRun {
                    key: "docs_m_authentication_48",
                    bold: false,
                }],
            ]),
            DocBlock::Cards(&[
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_authentication_49",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_authentication_50",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_authentication_51",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_authentication_52",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
            ]),
        ],
    },
    ManualSection {
        id: "invoices",
        icon: Icon::Receipt,
        filter: DocManualCategory::Finance,
        label_key: "docs_m_invoices_54",
        title_key: "docs_m_invoices_53",
        summary_key: "docs_m_invoices_55",
        blocks: &[
            DocBlock::Heading(&[DocRun {
                key: "docs_m_invoices_56",
                bold: false,
            }]),
            DocBlock::Cards(&[
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_invoices_57",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_invoices_58",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_invoices_59",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_invoices_60",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_invoices_61",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_invoices_62",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_invoices_63",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_invoices_64",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
            ]),
            DocBlock::Heading(&[DocRun {
                key: "docs_m_invoices_65",
                bold: false,
            }]),
            DocBlock::Paragraph(&[DocRun {
                key: "docs_m_invoices_66",
                bold: false,
            }]),
        ],
    },
    ManualSection {
        id: "contacts",
        icon: Icon::Users,
        filter: DocManualCategory::Finance,
        label_key: "docs_m_contacts_68",
        title_key: "docs_m_contacts_67",
        summary_key: "docs_m_contacts_69",
        blocks: &[
            DocBlock::Heading(&[DocRun {
                key: "docs_m_contacts_70",
                bold: false,
            }]),
            DocBlock::Paragraph(&[DocRun {
                key: "docs_m_contacts_71",
                bold: false,
            }]),
        ],
    },
    ManualSection {
        id: "pos",
        icon: Icon::CreditCard,
        filter: DocManualCategory::Finance,
        label_key: "docs_m_pos_73",
        title_key: "docs_m_pos_72",
        summary_key: "docs_m_pos_74",
        blocks: &[
            DocBlock::Heading(&[DocRun {
                key: "docs_m_pos_75",
                bold: false,
            }]),
            DocBlock::Paragraph(&[DocRun {
                key: "docs_m_pos_76",
                bold: false,
            }]),
        ],
    },
    ManualSection {
        id: "accounting",
        icon: Icon::Calculator,
        filter: DocManualCategory::Finance,
        label_key: "docs_m_accounting_78",
        title_key: "docs_m_accounting_77",
        summary_key: "docs_m_accounting_79",
        blocks: &[
            DocBlock::Heading(&[DocRun {
                key: "docs_m_accounting_80",
                bold: false,
            }]),
            DocBlock::Paragraph(&[DocRun {
                key: "docs_m_accounting_81",
                bold: false,
            }]),
        ],
    },
    ManualSection {
        id: "calendar",
        icon: Icon::Calendar,
        filter: DocManualCategory::Operations,
        label_key: "docs_m_calendar_83",
        title_key: "docs_m_calendar_82",
        summary_key: "docs_m_calendar_84",
        blocks: &[
            DocBlock::Heading(&[DocRun {
                key: "docs_m_calendar_85",
                bold: false,
            }]),
            DocBlock::Paragraph(&[DocRun {
                key: "docs_m_calendar_86",
                bold: false,
            }]),
            DocBlock::Heading(&[DocRun {
                key: "docs_m_calendar_87",
                bold: false,
            }]),
            DocBlock::Paragraph(&[DocRun {
                key: "docs_m_calendar_88",
                bold: false,
            }]),
            DocBlock::Heading(&[DocRun {
                key: "docs_m_calendar_89",
                bold: false,
            }]),
            DocBlock::Paragraph(&[DocRun {
                key: "docs_m_calendar_90",
                bold: false,
            }]),
        ],
    },
    ManualSection {
        id: "updates",
        icon: Icon::Shield,
        filter: DocManualCategory::Tools,
        label_key: "docs_m_updates_92",
        title_key: "docs_m_updates_91",
        summary_key: "docs_m_updates_93",
        blocks: &[
            DocBlock::Callout {
                tone: DocTone::Success,
                title: &[DocRun {
                    key: "docs_m_updates_94",
                    bold: false,
                }],
                bodies: &[&[DocRun {
                    key: "docs_m_updates_95",
                    bold: false,
                }]],
                bullets: &[],
            },
            DocBlock::Cards(&[
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_updates_96",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_updates_97",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_updates_98",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_updates_99",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
            ]),
            DocBlock::Callout {
                tone: DocTone::Accent,
                title: &[],
                bodies: &[
                    &[DocRun {
                        key: "docs_m_updates_100",
                        bold: false,
                    }],
                    &[DocRun {
                        key: "docs_m_updates_101",
                        bold: false,
                    }],
                    &[DocRun {
                        key: "docs_m_updates_102",
                        bold: false,
                    }],
                    &[DocRun {
                        key: "docs_m_updates_103",
                        bold: false,
                    }],
                ],
                bullets: &[],
            },
            DocBlock::Paragraph(&[DocRun {
                key: "docs_m_updates_104",
                bold: false,
            }]),
        ],
    },
    ManualSection {
        id: "therapy_practice",
        icon: Icon::Building,
        filter: DocManualCategory::Operations,
        label_key: "docs_m_therapy_practice_106",
        title_key: "docs_m_therapy_practice_105",
        summary_key: "docs_m_therapy_practice_107",
        blocks: &[
            DocBlock::Callout {
                tone: DocTone::Success,
                title: &[DocRun {
                    key: "docs_m_therapy_practice_108",
                    bold: false,
                }],
                bodies: &[&[DocRun {
                    key: "docs_m_therapy_practice_109",
                    bold: false,
                }]],
                bullets: &[],
            },
            DocBlock::Cards(&[
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_therapy_practice_110",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_therapy_practice_111",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_therapy_practice_112",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_therapy_practice_113",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_therapy_practice_114",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_therapy_practice_115",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
            ]),
        ],
    },
    ManualSection {
        id: "support_services",
        icon: Icon::Message,
        filter: DocManualCategory::Operations,
        label_key: "docs_m_support_services_117",
        title_key: "docs_m_support_services_116",
        summary_key: "docs_m_support_services_118",
        blocks: &[
            DocBlock::Callout {
                tone: DocTone::Accent,
                title: &[DocRun {
                    key: "docs_m_support_services_119",
                    bold: false,
                }],
                bodies: &[&[DocRun {
                    key: "docs_m_support_services_120",
                    bold: false,
                }]],
                bullets: &[],
            },
            DocBlock::Cards(&[
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_support_services_121",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_support_services_122",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_support_services_123",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_support_services_124",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
            ]),
        ],
    },
    ManualSection {
        id: "products_inventory",
        icon: Icon::Package,
        filter: DocManualCategory::Finance,
        label_key: "docs_m_products_inventory_126",
        title_key: "docs_m_products_inventory_125",
        summary_key: "docs_m_products_inventory_127",
        blocks: &[
            DocBlock::Callout {
                tone: DocTone::Warning,
                title: &[DocRun {
                    key: "docs_m_products_inventory_128",
                    bold: false,
                }],
                bodies: &[&[DocRun {
                    key: "docs_m_products_inventory_129",
                    bold: false,
                }]],
                bullets: &[],
            },
            DocBlock::Cards(&[
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_products_inventory_130",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_products_inventory_131",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_products_inventory_132",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_products_inventory_133",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_products_inventory_134",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_products_inventory_135",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
            ]),
        ],
    },
    ManualSection {
        id: "purchases_suppliers",
        icon: Icon::Cart,
        filter: DocManualCategory::Finance,
        label_key: "docs_m_purchases_suppliers_137",
        title_key: "docs_m_purchases_suppliers_136",
        summary_key: "docs_m_purchases_suppliers_138",
        blocks: &[
            DocBlock::Callout {
                tone: DocTone::Accent,
                title: &[DocRun {
                    key: "docs_m_purchases_suppliers_139",
                    bold: false,
                }],
                bodies: &[&[DocRun {
                    key: "docs_m_purchases_suppliers_140",
                    bold: false,
                }]],
                bullets: &[],
            },
            DocBlock::Cards(&[
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_purchases_suppliers_141",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_purchases_suppliers_142",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_purchases_suppliers_143",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_purchases_suppliers_144",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
            ]),
        ],
    },
    ManualSection {
        id: "restaurant_hospitality",
        icon: Icon::Bag,
        filter: DocManualCategory::Operations,
        label_key: "docs_m_restaurant_hospitality_146",
        title_key: "docs_m_restaurant_hospitality_145",
        summary_key: "docs_m_restaurant_hospitality_147",
        blocks: &[
            DocBlock::Callout {
                tone: DocTone::Warning,
                title: &[DocRun {
                    key: "docs_m_restaurant_hospitality_148",
                    bold: false,
                }],
                bodies: &[&[DocRun {
                    key: "docs_m_restaurant_hospitality_149",
                    bold: false,
                }]],
                bullets: &[],
            },
            DocBlock::Cards(&[
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_restaurant_hospitality_150",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_restaurant_hospitality_151",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_restaurant_hospitality_152",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_restaurant_hospitality_153",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_restaurant_hospitality_154",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_restaurant_hospitality_155",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
            ]),
        ],
    },
    ManualSection {
        id: "business_calculator",
        icon: Icon::Calculator,
        filter: DocManualCategory::Finance,
        label_key: "docs_m_business_calculator_157",
        title_key: "docs_m_business_calculator_156",
        summary_key: "docs_m_business_calculator_158",
        blocks: &[
            DocBlock::Callout {
                tone: DocTone::Success,
                title: &[DocRun {
                    key: "docs_m_business_calculator_159",
                    bold: false,
                }],
                bodies: &[&[DocRun {
                    key: "docs_m_business_calculator_160",
                    bold: false,
                }]],
                bullets: &[],
            },
            DocBlock::Cards(&[
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_business_calculator_161",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_business_calculator_162",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_business_calculator_163",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_business_calculator_164",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_business_calculator_165",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_business_calculator_166",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
            ]),
        ],
    },
    ManualSection {
        id: "textwerk",
        icon: Icon::PenLine,
        filter: DocManualCategory::Tools,
        label_key: "docs_m_textwerk_168",
        title_key: "docs_m_textwerk_167",
        summary_key: "docs_m_textwerk_169",
        blocks: &[
            DocBlock::Callout {
                tone: DocTone::Accent,
                title: &[DocRun {
                    key: "docs_m_textwerk_170",
                    bold: false,
                }],
                bodies: &[&[DocRun {
                    key: "docs_m_textwerk_171",
                    bold: false,
                }]],
                bullets: &[],
            },
            DocBlock::Callout {
                tone: DocTone::Neutral,
                title: &[DocRun {
                    key: "docs_m_textwerk_172",
                    bold: false,
                }],
                bodies: &[&[DocRun {
                    key: "docs_m_textwerk_173",
                    bold: false,
                }]],
                bullets: &[],
            },
            DocBlock::Cards(&[
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_textwerk_174",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_textwerk_175",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_textwerk_176",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_textwerk_177",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
            ]),
            DocBlock::Cards(&[
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_textwerk_178",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_textwerk_179",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_textwerk_180",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_textwerk_181",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
            ]),
        ],
    },
    ManualSection {
        id: "table",
        icon: Icon::Grid,
        filter: DocManualCategory::Tools,
        label_key: "docs_m_table_183",
        title_key: "docs_m_table_182",
        summary_key: "docs_m_table_184",
        blocks: &[
            DocBlock::Callout {
                tone: DocTone::Success,
                title: &[],
                bodies: &[&[DocRun {
                    key: "docs_m_table_185",
                    bold: false,
                }]],
                bullets: &[],
            },
            DocBlock::Callout {
                tone: DocTone::Neutral,
                title: &[],
                bodies: &[&[DocRun {
                    key: "docs_m_table_186",
                    bold: false,
                }]],
                bullets: &[],
            },
        ],
    },
    ManualSection {
        id: "widgets_desktop",
        icon: Icon::Grid,
        filter: DocManualCategory::Tools,
        label_key: "docs_m_widgets_desktop_188",
        title_key: "docs_m_widgets_desktop_187",
        summary_key: "docs_m_widgets_desktop_189",
        blocks: &[
            DocBlock::Callout {
                tone: DocTone::Accent,
                title: &[DocRun {
                    key: "docs_m_widgets_desktop_190",
                    bold: false,
                }],
                bodies: &[&[DocRun {
                    key: "docs_m_widgets_desktop_191",
                    bold: false,
                }]],
                bullets: &[],
            },
            DocBlock::Cards(&[
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_widgets_desktop_192",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_widgets_desktop_193",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_widgets_desktop_194",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_widgets_desktop_195",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_widgets_desktop_196",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_widgets_desktop_197",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
            ]),
        ],
    },
    ManualSection {
        id: "appstore_modules",
        icon: Icon::Layers,
        filter: DocManualCategory::Fundamentals,
        label_key: "docs_m_appstore_modules_199",
        title_key: "docs_m_appstore_modules_198",
        summary_key: "docs_m_appstore_modules_200",
        blocks: &[
            DocBlock::Callout {
                tone: DocTone::Accent,
                title: &[DocRun {
                    key: "docs_m_appstore_modules_201",
                    bold: false,
                }],
                bodies: &[&[DocRun {
                    key: "docs_m_appstore_modules_202",
                    bold: false,
                }]],
                bullets: &[],
            },
            DocBlock::Cards(&[
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_appstore_modules_203",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_appstore_modules_204",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_appstore_modules_205",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_appstore_modules_206",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
            ]),
        ],
    },
    ManualSection {
        id: "sync_integrations",
        icon: Icon::Refresh,
        filter: DocManualCategory::Tools,
        label_key: "docs_m_sync_integrations_208",
        title_key: "docs_m_sync_integrations_207",
        summary_key: "docs_m_sync_integrations_209",
        blocks: &[
            DocBlock::Callout {
                tone: DocTone::Success,
                title: &[DocRun {
                    key: "docs_m_sync_integrations_210",
                    bold: false,
                }],
                bodies: &[&[DocRun {
                    key: "docs_m_sync_integrations_211",
                    bold: false,
                }]],
                bullets: &[],
            },
            DocBlock::Cards(&[
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_sync_integrations_212",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_sync_integrations_213",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_sync_integrations_214",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_sync_integrations_215",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_sync_integrations_216",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_sync_integrations_217",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
            ]),
        ],
    },
    ManualSection {
        id: "poweruser_shortcuts",
        icon: Icon::Keyboard,
        filter: DocManualCategory::Tools,
        label_key: "docs_m_poweruser_shortcuts_219",
        title_key: "docs_m_poweruser_shortcuts_218",
        summary_key: "docs_m_poweruser_shortcuts_220",
        blocks: &[
            DocBlock::Callout {
                tone: DocTone::Neutral,
                title: &[DocRun {
                    key: "docs_m_poweruser_shortcuts_221",
                    bold: false,
                }],
                bodies: &[&[DocRun {
                    key: "docs_m_poweruser_shortcuts_222",
                    bold: false,
                }]],
                bullets: &[],
            },
            DocBlock::Cards(&[
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_poweruser_shortcuts_223",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_poweruser_shortcuts_224",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_poweruser_shortcuts_225",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_poweruser_shortcuts_226",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
                {
                    DocCard {
                        tone: DocTone::Neutral,
                        title: &[DocRun {
                            key: "docs_m_poweruser_shortcuts_227",
                            bold: false,
                        }],
                        bodies: &[&[DocRun {
                            key: "docs_m_poweruser_shortcuts_228",
                            bold: false,
                        }]],
                        bullets: &[],
                    }
                },
            ]),
        ],
    },
];

/// One card of the overview tab, the module matrix of the reference.
pub struct ShowcaseCard {
    /// App slug, used for the tile colour and icon.
    pub slug: &'static str,
    /// Card title.
    pub title_key: &'static str,
    /// Card description.
    pub body_key: &'static str,
    /// Green check line below the description.
    pub check_key: &'static str,
}

/// Heading of the module matrix.
pub const SHOWCASE_HEADING: &str = "docs_show_1";
/// Offline guarantee next to the heading.
pub const SHOWCASE_CHECK: &str = "docs_show_2";

/// The ten module cards of the reference overview.
pub const SHOWCASE_CARDS: &[ShowcaseCard] = &[
    ShowcaseCard {
        slug: "invoices",
        title_key: "docs_show_3",
        body_key: "docs_show_4",
        check_key: "docs_show_5",
    },
    ShowcaseCard {
        slug: "contacts",
        title_key: "docs_show_6",
        body_key: "docs_show_7",
        check_key: "docs_show_8",
    },
    ShowcaseCard {
        slug: "pos",
        title_key: "docs_show_9",
        body_key: "docs_show_10",
        check_key: "docs_show_11",
    },
    ShowcaseCard {
        slug: "accounting",
        title_key: "docs_show_12",
        body_key: "docs_show_13",
        check_key: "docs_show_14",
    },
    ShowcaseCard {
        slug: "products",
        title_key: "docs_show_15",
        body_key: "docs_show_16",
        check_key: "docs_show_17",
    },
    ShowcaseCard {
        slug: "calendar",
        title_key: "docs_show_18",
        body_key: "docs_show_19",
        check_key: "docs_show_20",
    },
    ShowcaseCard {
        slug: "therapie",
        title_key: "docs_show_21",
        body_key: "docs_show_22",
        check_key: "docs_show_23",
    },
    ShowcaseCard {
        slug: "restaurant",
        title_key: "docs_show_24",
        body_key: "docs_show_25",
        check_key: "docs_show_26",
    },
    ShowcaseCard {
        slug: "support",
        title_key: "docs_show_27",
        body_key: "docs_show_28",
        check_key: "docs_show_29",
    },
    ShowcaseCard {
        slug: "widgets",
        title_key: "docs_show_30",
        body_key: "docs_show_31",
        check_key: "docs_show_32",
    },
];
