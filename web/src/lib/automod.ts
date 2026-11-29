// Rule types and actions the backend understands. Keep the keys in sync with
// src/automod.rs (RULE_TYPES and ACTIONS).

export interface RuleTypeInfo {
  key: string;
  label: string;
  description: string;
  /** Extra field the rule needs to be able to match anything. */
  parameter: "keywords" | "threshold" | "none";
  parameterLabel: string;
  parameterHint: string;
  /** Number the backend uses when the rule carries no threshold. */
  defaultValue: number;
}

export const RULE_TYPES: RuleTypeInfo[] = [
  {
    key: "all_caps",
    label: "All Caps",
    description: "Flags messages written entirely in capital letters.",
    parameter: "threshold",
    parameterLabel: "Minimum letters",
    parameterHint: "How many letters a message needs before it counts.",
    defaultValue: 12,
  },
  {
    key: "bad_words",
    label: "Bad Words",
    description: "Flags messages that contain one of the blocked words.",
    parameter: "keywords",
    parameterLabel: "Blocked words",
    parameterHint: "One word per line. Matching ignores case.",
    defaultValue: 0,
  },
  {
    key: "chat_clearing",
    label: "Chat Clearing Newlines",
    description: "Flags messages that flood the chat with blank lines.",
    parameter: "threshold",
    parameterLabel: "Newlines",
    parameterHint: "How many line breaks before it counts.",
    defaultValue: 5,
  },
  {
    key: "duplicate_text",
    label: "Duplicate Text",
    description: "Flags the same message repeated several times in a row.",
    parameter: "threshold",
    parameterLabel: "Repeats",
    parameterHint: "How many copies before it counts.",
    defaultValue: 3,
  },
  {
    key: "character_count",
    label: "Character Count",
    description: "Flags messages longer than the allowed length.",
    parameter: "threshold",
    parameterLabel: "Maximum characters",
    parameterHint: "Messages longer than this are flagged.",
    defaultValue: 500,
  },
  {
    key: "links",
    label: "Links",
    description: "Flags links. Add allowed domains to let them through.",
    parameter: "keywords",
    parameterLabel: "Allowed domains",
    parameterHint: "One domain per line. Leave empty to block every link.",
    defaultValue: 0,
  },
  {
    key: "spam",
    label: "Spam",
    description: "Flags bursts of messages sent in a short window.",
    parameter: "threshold",
    parameterLabel: "Messages in 5 seconds",
    parameterHint: "How many messages in five seconds count as spam.",
    defaultValue: 5,
  },
];

export interface ActionInfo {
  key: string;
  label: string;
  description: string;
}

export const ACTIONS: ActionInfo[] = [
  { key: "warn", label: "Warn", description: "Records a warning and tells the member in chat." },
  { key: "delete", label: "Delete", description: "Deletes the message and leaves the member alone." },
  { key: "automute", label: "Automute", description: "Mutes the member for the default duration." },
  { key: "autoban", label: "Autoban", description: "Bans the member from the server." },
  { key: "instant_mute", label: "Instant Mute", description: "Deletes the message and mutes the member at once." },
];

export function ruleType(key: string): RuleTypeInfo | undefined {
  return RULE_TYPES.find((item) => item.key === key);
}

export function action(key: string): ActionInfo | undefined {
  return ACTIONS.find((item) => item.key === key);
}

export function ruleTypeLabel(key: string): string {
  return ruleType(key)?.label ?? "Custom";
}

export function actionLabel(key: string): string {
  return action(key)?.label ?? "Delete";
}
