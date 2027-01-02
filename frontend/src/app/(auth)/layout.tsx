import type { Metadata } from "next";
import type { ReactNode } from "react";
import Image from "next/image";
import Link from "next/link";
import { publicType } from "@/components/public/type";

import styles from "./login.module.css";

export const metadata: Metadata = {
  title: "Sign in",
  description: "Sign in to Defy '27 with your registered Google account.",
  robots: { index: false, follow: false },
};

export default function AuthLayout({ children }: { children: ReactNode }) {
  return (
    <div className={`defy-theme ${publicType.variable} ${styles.shell}`}>
      <header className="flex items-center justify-between">
        <Link
          href="/"
          className="cursor-pointer transition-opacity hover:opacity-80"
        >
          <Image
            src="/rectangle-logo.png"
            alt="Defy ’27"
            width={132}
            height={28}
            preload
            className="h-auto w-28 sm:w-32"
          />
        </Link>
        <Link href="/showcase" className="public-action action-glass">
          Showcase
        </Link>
      </header>

      <picture className={styles.art}>
        <source
          media="(max-width: 39.99rem), (max-width: 51.99rem) and (min-height: 30.01rem), (min-aspect-ratio: 3/1)"
          srcSet="/defy-ascent-wide.webp"
        />
        <Image
          src="/defy-ascent.webp"
          alt=""
          unoptimized
          fill
          fetchPriority="high"
          loading="eager"
          className="object-cover"
        />
      </picture>

      <main className="w-full max-w-[25rem] place-self-center">{children}</main>

      <footer className="flex items-center justify-between gap-3 text-xs text-foreground/55">
        <span>© 2027 Defy</span>
        <span>Project submissions</span>
      </footer>
    </div>
  );
}
