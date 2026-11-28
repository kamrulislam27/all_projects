export interface Member {
  id: string;
  name: string;
  active: boolean;
}

export interface Expense {
  id: string;
  date: string;
  month: string;
  item: string;
  quantity: number;
  amountCents: number;
  purchasedFrom: string;
  category: string;
  notes: string;
  createdAt: string;
}

export interface Payment {
  id: string;
  date: string;
  month: string;
  memberId: string;
  amountCents: number;
  method: string;
  notes: string;
  createdAt: string;
}

export type SettlementStatus = "pending" | "completed";

export interface Settlement {
  id: string;
  month: string;
  fromMemberId: string;
  toMemberId: string;
  amountCents: number;
  status: SettlementStatus;
  settlementDate: string;
}

export interface Settings {
  currency: string;
  householdName: string;
  accountingPeriod: string;
  appConfig: string;
}

export interface MonthState {
  members: Member[];
  settings: Settings;
  expenses: Expense[];
  payments: Payment[];
  settlements: Settlement[];
}

export interface BalanceRow {
  memberId: string;
  name: string;
  paidCents: number;
  shareCents: number;
  balanceCents: number;
}
