CREATE TABLE `grants` (
	`id` text PRIMARY KEY NOT NULL,
	`kind` text NOT NULL,
	`email` text,
	`code_hash` text,
	`visitor_id` text,
	`minutes` integer,
	`activated_at` integer,
	`expires_at` integer,
	`created_at` integer NOT NULL
);
--> statement-breakpoint
CREATE UNIQUE INDEX `grants_code_hash_unique` ON `grants` (`code_hash`);--> statement-breakpoint
CREATE TABLE `orders` (
	`id` text PRIMARY KEY NOT NULL,
	`tier` text NOT NULL,
	`email` text NOT NULL,
	`pence` integer NOT NULL,
	`currency` text NOT NULL,
	`provider` text NOT NULL,
	`invoice_id` text,
	`checkout_url` text,
	`secret_hash` text NOT NULL,
	`status` text NOT NULL,
	`grant_id` text,
	`created_at` integer NOT NULL,
	`paid_at` integer
);
--> statement-breakpoint
CREATE UNIQUE INDEX `orders_invoice_id_unique` ON `orders` (`invoice_id`);--> statement-breakpoint
CREATE INDEX `orders_email` ON `orders` (`email`);--> statement-breakpoint
CREATE TABLE `visitors` (
	`id` text PRIMARY KEY NOT NULL,
	`created_at` integer NOT NULL,
	`trial_claimed_at` integer
);
