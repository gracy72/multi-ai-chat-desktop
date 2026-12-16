import { DEFAULT_EXPERT_REVIEW_ROLES } from '../../../shared/constants';
import type { FanoutNode, PromptArg, StepNode, WorkflowGraph } from './types';

type ReviewPhase = 1 | 2 | 3 | 4;

const PHASE_BUILDERS: Record<ReviewPhase, string> = {
  1: 'expertreview.analysis',
  2: 'expertreview.review',
  3: 'expertreview.rebuttal',
  4: 'expertreview.reassess',
};

function questionArg(): PromptArg {
  return { kind: 'input', name: 'question' };
}

function aggregateArg(name: string): PromptArg {
  return { kind: 'aggregate', name };
}

function phaseArgs(phase: ReviewPhase): PromptArg[] {
  if (phase === 1) return [questionArg()];
  if (phase === 2) return [questionArg(), aggregateArg('phase1Responses')];
  if (phase === 3) return [questionArg(), aggregateArg('phase2Responses')];
  return [questionArg(), aggregateArg('phase2Responses'), aggregateArg('phase3Responses')];
}

function phaseTemplate(phase: ReviewPhase): FanoutNode['template'] {
  return {
    role: `phase${phase}`,
    label: { builder: `label.expertreview.phase${phase}` },
    status: {
      builder: 'status.expertreview.phase',
      args: [{ kind: 'literal', value: phase }, { kind: 'excludedReviewer' }],
    },
    provider: { type: 'target' },
    prompt: { builder: PHASE_BUILDERS[phase], args: phaseArgs(phase) },
    output: `phase${phase}Answer`,
    policy: 'serialRunStep',
  };
}

function phaseNode(phase: ReviewPhase): FanoutNode {
  return {
    kind: 'fanout',
    over: { type: 'targets' },
    template: phaseTemplate(phase),
    output: `phase${phase}Responses`,
    join: 'all',
    errorPolicy: 'swallow',
    named: true,
  };
}

const reportNode: StepNode = {
  kind: 'step',
  provider: { type: 'role', role: 'synthesis' },
  role: 'report',
  label: { builder: 'label.expertreview.report' },
  status: { builder: 'status.expertreview.report' },
  prompt: {
    builder: 'expertreview.report',
    args: [
      questionArg(),
      aggregateArg('phase1Responses'),
      aggregateArg('phase2Responses'),
      aggregateArg('phase3Responses'),
      aggregateArg('phase4Responses'),
      { kind: 'excludedReviewer' },
    ],
  },
  output: 'reportResponse',
  policy: 'serialRunStep',
};

export const expertReviewGraph: WorkflowGraph = {
  schemaVersion: 1,
  id: 'expertreview',
  version: 1,
  mode: 'expertreview',
  start: 'phase1',
  roles: {
    synthesis: { defaultProvider: DEFAULT_EXPERT_REVIEW_ROLES.synthesis, uiLabel: 'Synthesis' },
  },
  preflight: {
    kind: 'serial',
    requiredRoles: ['synthesis'],
  },
  nodes: {
    phase1: phaseNode(1),
    phase2: phaseNode(2),
    phase3: phaseNode(3),
    phase4: phaseNode(4),
    report: reportNode,
  },
  edges: [
    { from: 'phase1', to: 'phase2' },
    { from: 'phase2', to: 'phase3' },
    { from: 'phase3', to: 'phase4' },
    { from: 'phase4', to: 'report' },
  ],
  onComplete: { status: '' },
};
