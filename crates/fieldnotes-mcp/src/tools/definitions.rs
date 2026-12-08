use serde_json::{Value, json};

pub fn tool_definitions() -> Value {
    json!([
        {
            "name": "list_classes",
            "description": "List academic-year Classes in FieldNotes.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "include_archived": {
                        "type": "boolean",
                        "description": "When true, include archived Classes in addition to active Classes."
                    }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "create_class",
            "description": "Create a new academic-year Class (for example, name 'N2', academic_year '2026-27').",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": {
                        "type": "string",
                        "description": "Display name of the Class."
                    },
                    "academic_year": {
                        "type": "string",
                        "description": "Academic year label (for example, '2026-27')."
                    }
                },
                "required": ["name", "academic_year"],
                "additionalProperties": false
            }
        },
        {
            "name": "upsert_students",
            "description": "Create or update Students in a Class matched by case-insensitive short_name. When class_id is omitted, resolves the sole active Class.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "class_id": {
                        "type": "integer",
                        "description": "Optional Class ID. Omit when exactly one active Class exists."
                    },
                    "students": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "full_name": { "type": "string" },
                                "short_name": { "type": "string" },
                                "nickname": { "type": ["string", "null"] },
                                "pronouns": { "type": "string" },
                                "avatar_color": { "type": "string" },
                                "active": { "type": "boolean" }
                            },
                            "required": ["full_name", "short_name"],
                            "additionalProperties": false
                        }
                    }
                },
                "required": ["students"],
                "additionalProperties": false
            }
        },
        {
            "name": "list_students_with_coverage",
            "description": "List active Students in a Class for a reporting month (YYYY-MM) with Coverage Radar counts/threshold status and each Student's Report status (todo, draft, done).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "class_id": {
                        "type": "integer",
                        "description": "Optional Class ID. Omit when exactly one active Class exists."
                    },
                    "month": {
                        "type": "string",
                        "description": "Reporting month in YYYY-MM format."
                    }
                },
                "required": ["month"],
                "additionalProperties": false
            }
        },
        {
            "name": "create_observation",
            "description": "Create an Observation linked to one or more Students in a Class. Auto-creates missing Domain Tags and rejects zero-Student Observations.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "class_id": {
                        "type": "integer",
                        "description": "Optional Class ID. Omit when exactly one active Class exists."
                    },
                    "raw_text": {
                        "type": "string",
                        "description": "Observation prose text."
                    },
                    "student_ids": {
                        "type": "array",
                        "items": { "type": "integer" },
                        "minItems": 1,
                        "description": "One or more Student IDs belonging to the Class."
                    },
                    "is_quote": {
                        "type": "boolean",
                        "description": "True when the Observation is a verbatim Quote."
                    },
                    "is_milestone": {
                        "type": "boolean",
                        "description": "True when the Observation marks a developmental Milestone."
                    },
                    "starred": {
                        "type": "boolean",
                        "description": "True when bookmarked as Starred."
                    },
                    "context_text": {
                        "type": ["string", "null"],
                        "description": "Optional brief context or location (for example, 'Block Corner')."
                    },
                    "observed_at": {
                        "type": ["string", "null"],
                        "description": "Optional UTC RFC 3339 timestamp; defaults to now."
                    },
                    "tags": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Optional Domain Tag names (unknown tags are created automatically)."
                    }
                },
                "required": ["raw_text", "student_ids"],
                "additionalProperties": false
            }
        },
        {
            "name": "list_observations",
            "description": "List Observations for a Class with optional filters for Student, reporting month (YYYY-MM), since/until date bounds, late-prior-month unused rollover (include_prior_unused), include_used, include_duplicates, and starred_only. Annotates each Observation with per-Student used_in_report and collation group metadata.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "class_id": {
                        "type": "integer",
                        "description": "Optional Class ID. Omit when exactly one active Class exists."
                    },
                    "student_id": {
                        "type": "integer",
                        "description": "Optional Student ID filter."
                    },
                    "month": {
                        "type": "string",
                        "description": "Optional reporting month in YYYY-MM format."
                    },
                    "since": {
                        "type": "string",
                        "description": "Optional inclusive lower bound (RFC 3339 timestamp or YYYY-MM-DD)."
                    },
                    "until": {
                        "type": "string",
                        "description": "Optional inclusive upper bound (RFC 3339 timestamp or YYYY-MM-DD)."
                    },
                    "include_prior_unused": {
                        "type": "boolean",
                        "description": "When true alongside month, also include unused Observations from late in the preceding calendar month."
                    },
                    "include_used": {
                        "type": "boolean",
                        "description": "When false, exclude Observations already marked Used in the queried Report scope. Defaults to true."
                    },
                    "include_duplicates": {
                        "type": "boolean",
                        "description": "When true, include Observations folded into a Duplicate Cluster for the queried (Student, Month). Defaults to false."
                    },
                    "starred_only": {
                        "type": "boolean",
                        "description": "When true, return only Starred Observations."
                    }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "list_inbox_items",
            "description": "List Unsorted Inbox Items for a Class. By default returns only unresolved items.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "class_id": {
                        "type": "integer",
                        "description": "Optional Class ID. Omit when exactly one active Class exists."
                    },
                    "include_resolved": {
                        "type": "boolean",
                        "description": "When true, include already-resolved Inbox Items."
                    }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "create_inbox_item",
            "description": "Create an Unsorted Inbox Item (source = 'mcp') for raw untriaged classroom text or voice transcripts.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "class_id": {
                        "type": "integer",
                        "description": "Optional Class ID. Omit when exactly one active Class exists."
                    },
                    "raw_text": {
                        "type": "string",
                        "description": "Raw untriaged note or transcript text."
                    },
                    "captured_at": {
                        "type": ["string", "null"],
                        "description": "Optional UTC RFC 3339 timestamp; defaults to now."
                    }
                },
                "required": ["raw_text"],
                "additionalProperties": false
            }
        },
        {
            "name": "resolve_inbox_item",
            "description": "Mark an Unsorted Inbox Item as resolved (for example, after splitting it into Observations via create_observation).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "inbox_item_id": {
                        "type": "integer",
                        "description": "ID of the Inbox Item to mark resolved."
                    }
                },
                "required": ["inbox_item_id"],
                "additionalProperties": false
            }
        },
        {
            "name": "group_observations",
            "description": "Create or replace a per-Student monthly Progression or Duplicate Cluster. Scoped strictly to (student_id, month), enforces at-most-one group per (student_id, month, observation_id), and refuses to overwrite teacher-edited groups or un-folded override markers unless force is true.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "student_id": {
                        "type": "integer",
                        "description": "Student ID."
                    },
                    "month": {
                        "type": "string",
                        "description": "Reporting month in YYYY-MM format."
                    },
                    "group_type": {
                        "type": "string",
                        "enum": ["progression", "duplicate_cluster"],
                        "description": "Kind of collation group: progression or duplicate_cluster."
                    },
                    "observation_ids": {
                        "type": "array",
                        "items": { "type": "integer" },
                        "minItems": 1,
                        "description": "One or more Observation IDs linked to this Student."
                    },
                    "summary_text": {
                        "type": ["string", "null"],
                        "description": "Optional brief growth summary (used for Progressions)."
                    },
                    "force": {
                        "type": "boolean",
                        "description": "Explicitly overwrite teacher-edited groups or un-fold override markers. Defaults to false."
                    }
                },
                "required": ["student_id", "month", "group_type", "observation_ids"],
                "additionalProperties": false
            }
        },
        {
            "name": "get_previous_report",
            "description": "Fetch the preceding calendar month's Report for a Student (prior text, status, and used_observation_ids) to avoid repetition across months.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "student_id": {
                        "type": "integer",
                        "description": "Student ID."
                    },
                    "month": {
                        "type": "string",
                        "description": "Current reporting month in YYYY-MM format (looks up month - 1)."
                    }
                },
                "required": ["student_id", "month"],
                "additionalProperties": false
            }
        },
        {
            "name": "save_report_draft",
            "description": "Save or update a Draft monthly Report for a Student and replace its per-Report Used Observation links. Never sets status to done. Rejects overwriting a done Report or teacher-edited Draft unless force is true.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "student_id": {
                        "type": "integer",
                        "description": "Student ID."
                    },
                    "month": {
                        "type": "string",
                        "description": "Reporting month in YYYY-MM format."
                    },
                    "draft_text": {
                        "type": "string",
                        "description": "Single-narrative monthly Report draft prose."
                    },
                    "used_observation_ids": {
                        "type": "array",
                        "items": { "type": "integer" },
                        "description": "Observation IDs referenced in this Report (marked Used strictly for this Student's Report)."
                    },
                    "force": {
                        "type": "boolean",
                        "description": "Explicitly overwrite a Done Report or teacher-edited Draft. Defaults to false."
                    }
                },
                "required": ["student_id", "month", "draft_text", "used_observation_ids"],
                "additionalProperties": false
            }
        }
    ])
}
