"use client";

import { useRef, useState } from "react";
import { Plus, Trash2 } from "lucide-react";

import { TagListInput } from "@/components/projects/tag-list-input";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { cn } from "@/lib/utils";
import type { ProjectDraftState } from "@/components/projects/draft-state";
import type { DeploymentNetwork, TechStackDto } from "@/types/api/projects";

interface TechContractsStepProps {
  draft: ProjectDraftState;
  onChange: (patch: Partial<ProjectDraftState>) => void;
  disabled: boolean;
  fieldError: (path: string) => string | undefined;
}

const MAX_DEPLOYMENTS = 15;
const NETWORKS: { value: DeploymentNetwork; label: string }[] = [
  { value: "MAINNET", label: "Mainnet" },
  { value: "TESTNET", label: "Testnet" },
  { value: "LOCALNET", label: "Localnet" },
];

export function TechContractsStep({
  draft,
  onChange,
  disabled,
  fieldError,
}: TechContractsStepProps) {
  const [removeIdx, setRemoveIdx] = useState<number | null>(null);
  const nextDepIdRef = useRef(draft.deployments.length);
  const [depIds, setDepIds] = useState<number[]>(() =>
    draft.deployments.map((_, i) => i),
  );
  const resolvedDepIds: string[] = draft.deployments.map((_, idx) =>
    idx < depIds.length ? String(depIds[idx]) : `dep-${idx}`,
  );

  const updateStack = <K extends keyof TechStackDto>(
    key: K,
    values: TechStackDto[K],
  ) => {
    onChange({
      techStack: {
        ...draft.techStack,
        [key]: values,
      },
    });
  };

  const addDeployment = () => {
    if (draft.deployments.length >= MAX_DEPLOYMENTS) return;
    const base = depIds.slice(0, draft.deployments.length);
    while (base.length < draft.deployments.length) {
      base.push(nextDepIdRef.current++);
    }
    base.push(nextDepIdRef.current++);
    setDepIds(base);
    onChange({
      deployments: [
        ...draft.deployments,
        {
          contractName: "",
          contractAddress: "",
          chain: "",
          network: "TESTNET",
          explorerUrl: "",
        },
      ],
    });
  };

  const updateDeployment = (
    idx: number,
    patch: Partial<ProjectDraftState["deployments"][number]>,
  ) => {
    onChange({
      deployments: draft.deployments.map((d, i) =>
        i === idx ? { ...d, ...patch } : d,
      ),
    });
  };

  const removeDeployment = (idx: number) => {
    const base = depIds.slice(0, draft.deployments.length);
    while (base.length < draft.deployments.length) {
      base.push(nextDepIdRef.current++);
    }
    setDepIds(base.filter((_, i) => i !== idx));
    onChange({
      deployments: draft.deployments.filter((_, i) => i !== idx),
    });
  };

  const requestRemoveDeployment = (idx: number) => {
    const dep = draft.deployments[idx];
    const hasContent =
      Boolean(dep?.contractName.trim()) ||
      Boolean(dep?.contractAddress.trim()) ||
      Boolean(dep?.chain.trim()) ||
      Boolean(dep?.explorerUrl?.trim());
    if (hasContent) {
      setRemoveIdx(idx);
    } else {
      removeDeployment(idx);
    }
  };

  return (
    <div className="space-y-8">
      <div className="space-y-1">
        <h2 className="text-lg font-medium text-foreground">
          Tech stack and contracts
        </h2>
        <p className="text-sm text-muted-foreground">
          Categorize the technologies powering your build and list deployed contracts
        </p>
      </div>

      <section className="grid gap-6 sm:grid-cols-2">
        <TagListInput
          id="stack-languages"
          label="Languages"
          placeholder="Rust, TypeScript, Solidity"
          values={draft.techStack.languages}
          onChange={(v) => updateStack("languages", v)}
          maxItems={10}
          maxLength={50}
          disabled={disabled}
          error={fieldError("techStack.languages")}
          hint="At least one language is required"
        />

        <TagListInput
          id="stack-frameworks"
          label="Frameworks and libraries"
          placeholder="Next.js, Axum, Foundry"
          values={draft.techStack.frameworks}
          onChange={(v) => updateStack("frameworks", v)}
          maxItems={15}
          maxLength={50}
          disabled={disabled}
          error={fieldError("techStack.frameworks")}
        />

        <TagListInput
          id="stack-web3"
          label="Web3 tech"
          placeholder="wagmi, viem, IPFS, The Graph"
          values={draft.techStack.web3Tech}
          onChange={(v) => updateStack("web3Tech", v)}
          maxItems={15}
          maxLength={50}
          disabled={disabled}
          error={fieldError("techStack.web3Tech")}
        />

        <TagListInput
          id="stack-ai"
          label="AI and ML"
          placeholder="PyTorch, LangGraph, Whisper"
          values={draft.techStack.aiAndMl}
          onChange={(v) => updateStack("aiAndMl", v)}
          maxItems={15}
          maxLength={50}
          disabled={disabled}
          error={fieldError("techStack.aiAndMl")}
        />

        <TagListInput
          id="stack-infra"
          label="Databases and infra"
          placeholder="PostgreSQL, Cloudflare R2, Redis"
          values={draft.techStack.databasesAndInfra}
          onChange={(v) => updateStack("databasesAndInfra", v)}
          maxItems={15}
          maxLength={50}
          disabled={disabled}
          error={fieldError("techStack.databasesAndInfra")}
        />

        <TagListInput
          id="stack-other"
          label="Other tools"
          placeholder="Docker, Figma, Playwright"
          values={draft.techStack.otherTools}
          onChange={(v) => updateStack("otherTools", v)}
          maxItems={15}
          maxLength={50}
          disabled={disabled}
          error={fieldError("techStack.otherTools")}
        />
      </section>

      <section className="space-y-4 border-t border-border pt-6">
        <TagListInput
          id="project-chains"
          label="Target chains"
          placeholder="Base, Ethereum, Arbitrum, Solana"
          values={draft.chains}
          onChange={(chains) => onChange({ chains })}
          maxItems={10}
          maxLength={50}
          disabled={disabled}
          error={fieldError("chains")}
          hint="At least one blockchain is required"
        />
      </section>

      <section className="space-y-4 border-t border-border pt-6">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h3 className="text-sm font-medium text-foreground">
              Smart contract deployments{" "}
              <span className="font-normal text-muted-foreground">
                (optional)
              </span>
            </h3>
            <p className="text-xs text-muted-foreground">
              Add up to {MAX_DEPLOYMENTS} deployed contracts or program IDs
            </p>
          </div>
          {!disabled && draft.deployments.length < MAX_DEPLOYMENTS && (
            <Button
              type="button"
              variant="outline"
              size="sm"
              onClick={addDeployment}
            >
              <Plus className="size-4" strokeWidth={1.5} aria-hidden="true" />
              <span>Add contract</span>
            </Button>
          )}
        </div>

        {fieldError("deployments") && (
          <p role="alert" className="text-xs text-destructive">
            {fieldError("deployments")}
          </p>
        )}

        {draft.deployments.length === 0 ? (
          <div className="rounded-sm border border-dashed border-border bg-card p-6 text-center text-sm text-muted-foreground">
            No contract deployments listed
          </div>
        ) : (
          <div className="divide-y divide-border border-t border-border">
            {draft.deployments.map((dep, idx) => {
              const depId = resolvedDepIds[idx];
              return (
              <div key={depId} className="space-y-4 py-5">
                <div className="flex items-center justify-between">
                  <span className="font-mono text-xs text-muted-foreground tabular-nums">
                    Contract {idx + 1}
                  </span>
                  {!disabled && (
                    <Button
                      type="button"
                      variant="ghost"
                      size="sm"
                      onClick={() => requestRemoveDeployment(idx)}
                      className="text-muted-foreground hover:text-destructive"
                    >
                      <Trash2
                        className="size-3.5"
                        strokeWidth={1.5}
                        aria-hidden="true"
                      />
                      <span>Remove</span>
                    </Button>
                  )}
                </div>

                <div className="grid gap-4 sm:grid-cols-2">
                  <div className="space-y-1.5">
                    <Label htmlFor={`dep-name-${idx}`} className="text-xs text-muted-foreground">
                      Contract name
                    </Label>
                    <Input
                      id={`dep-name-${idx}`}
                      maxLength={80}
                      disabled={disabled}
                      value={dep.contractName}
                      aria-invalid={Boolean(
                        fieldError(`deployments[${idx}].contractName`),
                      )}
                      placeholder="VaultEscrow"
                      onChange={(e) =>
                        updateDeployment(idx, { contractName: e.target.value })
                      }
                    />
                    {fieldError(`deployments[${idx}].contractName`) && (
                      <p role="alert" className="text-xs text-destructive">
                        {fieldError(`deployments[${idx}].contractName`)}
                      </p>
                    )}
                  </div>
                  <div className="space-y-1.5">
                    <Label htmlFor={`dep-chain-${idx}`} className="text-xs text-muted-foreground">
                      Chain
                    </Label>
                    <Input
                      id={`dep-chain-${idx}`}
                      maxLength={60}
                      disabled={disabled}
                      value={dep.chain}
                      aria-invalid={Boolean(
                        fieldError(`deployments[${idx}].chain`),
                      )}
                      placeholder="Base"
                      onChange={(e) =>
                        updateDeployment(idx, { chain: e.target.value })
                      }
                    />
                    {fieldError(`deployments[${idx}].chain`) && (
                      <p role="alert" className="text-xs text-destructive">
                        {fieldError(`deployments[${idx}].chain`)}
                      </p>
                    )}
                  </div>
                </div>

                <div className="space-y-1.5">
                  <Label htmlFor={`dep-addr-${idx}`} className="text-xs text-muted-foreground">
                    Contract address or program ID
                  </Label>
                  <Input
                    id={`dep-addr-${idx}`}
                    maxLength={128}
                    disabled={disabled}
                    value={dep.contractAddress}
                    aria-invalid={Boolean(
                      fieldError(`deployments[${idx}].contractAddress`),
                    )}
                    placeholder="0x..."
                    className="font-mono text-xs tabular-nums"
                    onChange={(e) =>
                      updateDeployment(idx, { contractAddress: e.target.value })
                    }
                  />
                  {fieldError(`deployments[${idx}].contractAddress`) && (
                    <p role="alert" className="text-xs text-destructive">
                      {fieldError(`deployments[${idx}].contractAddress`)}
                    </p>
                  )}
                </div>

                <div className="grid gap-4 sm:grid-cols-2">
                  <div className="space-y-1.5">
                    <span className="block text-xs text-muted-foreground">
                      Network
                    </span>
                    <div
                      className="flex gap-1"
                      role="group"
                      aria-label={`Network for contract ${idx + 1}`}
                    >
                      {NETWORKS.map((net) => {
                        const active = dep.network === net.value;
                        return (
                          <button
                            key={net.value}
                            type="button"
                            disabled={disabled}
                            aria-pressed={active}
                            onClick={() =>
                              updateDeployment(idx, { network: net.value })
                            }
                            className={cn(
                              "h-9 flex-1 rounded-sm border px-2 text-xs transition-colors disabled:cursor-not-allowed disabled:opacity-50",
                              active
                                ? "border-primary bg-secondary/40 font-medium text-primary"
                                : "border-border bg-background text-muted-foreground hover:text-foreground",
                            )}
                          >
                            {net.label}
                          </button>
                        );
                      })}
                    </div>
                  </div>
                  <div className="space-y-1.5">
                    <Label htmlFor={`dep-explorer-${idx}`} className="text-xs text-muted-foreground">
                      Explorer URL (optional)
                    </Label>
                    <Input
                      id={`dep-explorer-${idx}`}
                      type="url"
                      maxLength={2048}
                      disabled={disabled}
                      value={dep.explorerUrl ?? ""}
                      aria-invalid={Boolean(
                        fieldError(`deployments[${idx}].explorerUrl`),
                      )}
                      placeholder="https://basescan.org/address/0x..."
                      onChange={(e) =>
                        updateDeployment(idx, { explorerUrl: e.target.value })
                      }
                    />
                    {fieldError(`deployments[${idx}].explorerUrl`) && (
                      <p role="alert" className="text-xs text-destructive">
                        {fieldError(`deployments[${idx}].explorerUrl`)}
                      </p>
                    )}
                  </div>
                </div>
              </div>
              );
            })}
          </div>
        )}
      </section>

      <Dialog
        open={removeIdx !== null}
        onOpenChange={(open) => {
          if (!open) setRemoveIdx(null);
        }}
      >
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Remove contract deployment?</DialogTitle>
            <DialogDescription>
              This removes the contract details from your draft. Save your draft afterward to apply it.
            </DialogDescription>
          </DialogHeader>
          <DialogFooter>
            <Button
              type="button"
              variant="ghost"
              onClick={() => setRemoveIdx(null)}
            >
              Cancel
            </Button>
            <Button
              type="button"
              variant="destructive"
              onClick={() => {
                if (removeIdx !== null) removeDeployment(removeIdx);
                setRemoveIdx(null);
              }}
            >
              Remove
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}
