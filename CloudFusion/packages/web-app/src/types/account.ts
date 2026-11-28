export interface CloudAccount {
  id: string;
  provider: string;
  name?: string;
  status: "active" | "pending" | "failed";
  created_at?: string;
  updated_at?: string;
}

export interface Transfer {
  id: string;
  source_account: string;
  destination_account: string;
  source_path: string;
  destination_path: string;
  status: "pending" | "in_progress" | "completed" | "failed";
  created_at: string;
  execution_method?: "cloud" | "local";
}

export interface File {
  id: string;
  name: string;
  type: "file" | "folder";
  size: number;
  path: string;
  account_id: string;
  modified_at: string;
}
