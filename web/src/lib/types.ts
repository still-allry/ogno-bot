export interface Me {
  email: string;
  avatarInitial: string;
  csrf: string;
  guildName: string;
}

export interface Dashboard {
  period: string;
  totalMembers: number;
  online: number;
  joined: number;
  left: number;
  net: number;
  messages: number;
  avgDailyChatters: number;
  automod: number;
  modActions: number;
  memberPoints: { label: string; members: number; online: number }[];
  joinPoints: { label: string; joined: number; left: number }[];
  recent: Case[];
}

export interface Settings {
  nickname: string;
  timezone: string;
  language: string;
  managerRoles: string[];
  updatesChannel: string;
  disableWarnings: boolean;
}

export interface ModuleItem {
  key: string;
  name: string;
  description: string;
  enabled: boolean;
}

export interface CommandItem {
  name: string;
  description: string;
  enabled: boolean;
}

export interface CommandGroup {
  category: string;
  commands: CommandItem[];
}

export interface ServerConfig {
  welcomeChannel: string;
  logChannel: string;
  welcomeMessage: string;
  autoroles: string[];
  lockdownChannels: string[];
}

export interface Case {
  id: number;
  caseNo: number;
  kind: string;
  targetId: string;
  targetTag: string;
  moderatorTag: string;
  reason: string;
  active: boolean;
  created: string;
}

export interface Note {
  id: number;
  targetTag: string;
  authorTag: string;
  content: string;
  created: string;
}

export interface CustomCommand {
  id: number;
  name: string;
  response: string;
}

export interface Rank {
  id: number;
  roleId: string;
  label: string;
}

export interface ReactionRole {
  id: number;
  channelId: string;
  messageId: string;
  emoji: string;
  roleId: string;
}

export interface AutomodRule {
  id: number;
  name: string;
  ruleType: string;
  description: string;
  enabled: boolean;
  action: string;
  affectedRoles: string[];
  ignoredRoles: string[];
  affectedChannels: string[];
  ignoredChannels: string[];
  logChannelId: string;
  customResponse: string;
  keywords: string[];
  threshold: number;
}

export interface AutomodSettings {
  defaultAction: string;
  defaultLogChannelId: string;
  muteDuration: number;
  deleteMessage: boolean;
  ignoreBots: boolean;
  ignoreStaff: boolean;
  maxWarnings: number;
}

export interface DiscordOption {
  id: string;
  name: string;
}

export interface AutomodContext {
  roles: DiscordOption[];
  channels: DiscordOption[];
}
