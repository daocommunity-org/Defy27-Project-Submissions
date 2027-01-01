import type { Metadata } from "next";
import { Ubuntu, Ubuntu_Mono } from "next/font/google";

import { QueryProvider } from "@/components/providers/query-provider";
import "./globals.css";

const ubuntu = Ubuntu({
  subsets: ["latin"],
  weight: ["300", "400", "500", "700"],
  variable: "--font-ubuntu",
  display: "swap",
});

const ubuntuMono = Ubuntu_Mono({
  subsets: ["latin"],
  weight: ["400", "700"],
  variable: "--font-ubuntu-mono",
  display: "swap",
});

export const metadata: Metadata = {
  title: "Defy '27 — Project Submissions",
  description: "Hackathon project submissions platform for Defy '27.",
  icons: {
    icon: [{ url: "/defy27-log.png", type: "image/png" }],
    shortcut: ["/defy27-log.png"],
    apple: [{ url: "/defy27-log.png", type: "image/png" }],
  },
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html
      lang="en"
      className={`${ubuntu.variable} ${ubuntuMono.variable} dark`}
    >
      <body>
        <QueryProvider>{children}</QueryProvider>
      </body>
    </html>
  );
}
