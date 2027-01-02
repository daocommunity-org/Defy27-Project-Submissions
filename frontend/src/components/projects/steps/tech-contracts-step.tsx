"use client";

import { useRef, useState } from "react";
import { Plus } from "lucide-react";

import { DeploymentFields } from "@/components/projects/deployment-fields";
import { EntryRow } from "@/components/projects/entry-row";
import { TagListInput } from "@/components/projects/tag-list-input";
import { Button } from "@/components/ui/button";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import type { ProjectDraftState } from "@/components/projects/draft-state";

interface TechContractsStepProps {
  draft: ProjectDraftState;
  onChange: (patch: Partial<ProjectDraftState>) => void;
  disabled: boolean;
  fieldError: (path: string) => string | undefined;
}

const optionalTools = [
  ["frameworks", "Frameworks and libraries", "Next.js, Axum"],
  ["web3Tech", "Web3 tools", "viem, IPFS"],
  ["aiAndMl", "AI and machine learning", "PyTorch, Whisper"],
  ["databasesAndInfra", "Databases and infrastructure", "PostgreSQL, Redis"],
  ["otherTools", "Other tools", "Docker, Figma"],
] as const;

export function TechContractsStep({
  draft,
  onChange,
  disabled,
  fieldError,
}: TechContractsStepProps) {
  const { techStack, deployments } = draft;
  const [expanded, setExpanded] = useState<number | null>(null);
  const nextDepIdRef = useRef(deployments.length);
  const [depIds, setDepIds] = useState<number[]>(() =>
    deployments.map((_, i) => i),
  );
  const resolvedDepIds: string[] = deployments.map((_, idx) =>
    idx < depIds.length ? String(depIds[idx]) : `dep-${idx}`,
  );

  const addContract = () => {
    if (disabled || deployments.length >= 15) return;
    const base = depIds.slice(0, deployments.length);
    while (base.length < deployments.length) {
      base.push(nextDepIdRef.current++);
    }
    base.push(nextDepIdRef.current++);
    setDepIds(base);
    onChange({
      deployments: [
        ...deployments,
        {
          contractName: "",
          contractAddress: "",
          network: "TESTNET",
          chain: "",
          explorerUrl: "",
        },
      ],
    });
    setExpanded(deployments.length);
  };

  const stackHasError =
    Boolean(fieldError("techStack.languages")) ||
    optionalTools.some(([key]) => Boolean(fieldError(`techStack.${key}`)));
  const chainsHasError = Boolean(fieldError("chains"));
  const contractsHasError =
    Boolean(fieldError("deployments")) ||
    deployments.some((_, idx) => Boolean(fieldError(`deployments[${idx}]`)));

  const tagProps = { disabled, maxLength: 50, maxItems: 10 };

  return (
    <div className="@container space-y-6">
      <header className="space-y-1">
        <h2 className="text-lg font-medium">Tech stack and contracts</h2>
        <p className="text-sm text-muted-foreground">
          Add at least one language and one chain. Press Enter or use commas to
          separate items.
        </p>
      </header>

      <Tabs defaultValue="stack" className="w-full gap-6">
        <TabsList
          className="site-nav glass-surface inline-flex h-auto w-fit items-center gap-1 rounded-full p-1"
        >
          <TabsTrigger
            value="stack"
            className="flex-none gap-2 rounded-full px-4 py-1.5 text-sm font-medium text-muted-foreground transition-colors hover:text-foreground data-active:bg-foreground/10 data-active:text-foreground data-active:shadow-none dark:data-active:border-transparent dark:data-active:bg-foreground/10"
          >
            <span>Tech stack</span>
            {stackHasError && (
              <span
                className="size-1.5 rounded-full bg-destructive"
                aria-label="Has validation error"
              />
            )}
          </TabsTrigger>
          <TabsTrigger
            value="chains"
            className="flex-none gap-2 rounded-full px-4 py-1.5 text-sm font-medium text-muted-foreground transition-colors hover:text-foreground data-active:bg-foreground/10 data-active:text-foreground data-active:shadow-none dark:data-active:border-transparent dark:data-active:bg-foreground/10"
          >
            <span>Chains</span>
            {draft.chains.length > 0 && (
              <span className="font-mono text-xs text-muted-foreground tabular-nums">
                {draft.chains.length}
              </span>
            )}
            {chainsHasError && (
              <span
                className="size-1.5 rounded-full bg-destructive"
                aria-label="Has validation error"
              />
            )}
          </TabsTrigger>
          <TabsTrigger
            value="contracts"
            className="flex-none gap-2 rounded-full px-4 py-1.5 text-sm font-medium text-muted-foreground transition-colors hover:text-foreground data-active:bg-foreground/10 data-active:text-foreground data-active:shadow-none dark:data-active:border-transparent dark:data-active:bg-foreground/10"
          >
            <span>Contracts</span>
            {deployments.length > 0 && (
              <span className="font-mono text-xs text-muted-foreground tabular-nums">
                {deployments.length}
              </span>
            )}
            {contractsHasError && (
              <span
                className="size-1.5 rounded-full bg-destructive"
                aria-label="Has validation error"
              />
            )}
          </TabsTrigger>
        </TabsList>

        <TabsContent value="stack" className="mt-0">
          <div className="grid gap-5 @lg:grid-cols-2">
            <TagListInput
              {...tagProps}
              id="stack-languages"
              label="Languages"
              placeholder="Rust, TypeScript"
              values={techStack.languages}
              error={fieldError("techStack.languages")}
              onChange={(languages) =>
                onChange({ techStack: { ...techStack, languages } })
              }
            />
            {optionalTools.map(([key, label, placeholder]) => (
              <TagListInput
                key={key}
                {...tagProps}
                id={`stack-${key}`}
                label={label}
                placeholder={placeholder}
                maxItems={15}
                values={techStack[key]}
                error={fieldError(`techStack.${key}`)}
                onChange={(values) =>
                  onChange({ techStack: { ...techStack, [key]: values } })
                }
              />
            ))}
          </div>
        </TabsContent>

        <TabsContent value="chains" className="mt-0">
          <div className="max-w-xl">
            <TagListInput
              {...tagProps}
              id="project-chains"
              label="Target chains"
              placeholder="Base, Ethereum, Arbitrum, Solana"
              values={draft.chains}
              error={fieldError("chains")}
              onChange={(chains) => onChange({ chains })}
            />
          </div>
        </TabsContent>

        <TabsContent value="contracts" className="mt-0 space-y-4">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <h3 className="text-sm font-medium">
              Deployed contracts{" "}
              <span className="font-normal text-muted-foreground">
                (optional)
              </span>
            </h3>
            {!disabled && deployments.length < 15 && (
              <Button variant="outline" size="sm" onClick={addContract}>
                <Plus aria-hidden strokeWidth={1.5} />
                Add contract
              </Button>
            )}
          </div>

          {fieldError("deployments") && (
            <p role="alert" className="text-xs text-destructive">
              {fieldError("deployments")}
            </p>
          )}

          {deployments.length === 0 ? (
            <div className="rounded-xl border border-dashed border-border bg-background/40 p-6 text-center text-sm text-muted-foreground">
              No contract deployments listed
            </div>
          ) : (
            deployments.map((deployment, index) => (
              <EntryRow
                key={resolvedDepIds[index]}
                name={deployment.contractName.trim() || `Contract ${index + 1}`}
                expanded={expanded === index}
                toggle={() => setExpanded(expanded === index ? null : index)}
                error={fieldError(`deployments[${index}]`)}
                onRemove={
                  disabled
                    ? undefined
                    : () => {
                        const base = depIds.slice(0, deployments.length);
                        while (base.length < deployments.length) {
                          base.push(nextDepIdRef.current++);
                        }
                        setDepIds(base.filter((_, i) => i !== index));
                        onChange({
                          deployments: deployments.filter(
                            (_, i) => i !== index,
                          ),
                        });
                        if (expanded !== null && expanded >= index)
                          setExpanded(expanded === index ? null : expanded - 1);
                      }
                }
              >
                <DeploymentFields
                  deployment={deployment}
                  index={index}
                  disabled={disabled}
                  fieldError={fieldError}
                  update={(patch) =>
                    onChange({
                      deployments: deployments.map((item, i) =>
                        i === index ? { ...item, ...patch } : item,
                      ),
                    })
                  }
                />
              </EntryRow>
            ))
          )}
        </TabsContent>
      </Tabs>
    </div>
  );
}
