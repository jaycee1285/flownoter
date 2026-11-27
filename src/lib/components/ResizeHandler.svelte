<script lang="ts">
  import { useSvelteFlow } from '@xyflow/svelte';
  import { createEventDispatcher } from 'svelte';
  import { onMount } from 'svelte';

  type Extent = [[number, number], [number, number]];
  type ExtentChangePayload = { translateExtent: Extent; nodeExtent: Extent };

  const dispatch = createEventDispatcher<{ extentchange: ExtentChangePayload }>();
  const { fitView, getNodes, getNodesBounds, getViewport } = useSvelteFlow();

  onMount(() => {
    let resizeTimeout: ReturnType<typeof setTimeout>;
    let resizeObserver: ResizeObserver | null = null;
    let mutationObserver: MutationObserver | null = null;
    const BOUNDS_PADDING = 80;

    const scheduleFitView = () => {
      clearTimeout(resizeTimeout);
      resizeTimeout = setTimeout(() => {
        const flowContainer = document.querySelector('.flow-container') as HTMLElement | null;
        const nodes = getNodes();

        if (flowContainer && nodes.length > 0) {
          const nodeBounds = getNodesBounds(nodes.map((node) => node.id));
          const viewport = getViewport();
          const zoom = Math.max(viewport.zoom, 0.01);
          const viewportWidthInFlow = flowContainer.clientWidth / zoom;
          const viewportHeightInFlow = flowContainer.clientHeight / zoom;

          dispatch('extentchange', {
            translateExtent: [
              [
                nodeBounds.x - viewportWidthInFlow / 2 - BOUNDS_PADDING,
                nodeBounds.y - viewportHeightInFlow / 2 - BOUNDS_PADDING,
              ],
              [
                nodeBounds.x + nodeBounds.width + viewportWidthInFlow / 2 + BOUNDS_PADDING,
                nodeBounds.y + nodeBounds.height + viewportHeightInFlow / 2 + BOUNDS_PADDING,
              ],
            ],
            nodeExtent: [
              [nodeBounds.x - BOUNDS_PADDING, nodeBounds.y - BOUNDS_PADDING],
              [nodeBounds.x + nodeBounds.width + BOUNDS_PADDING, nodeBounds.y + nodeBounds.height + BOUNDS_PADDING],
            ],
          });
        }

        fitView({ padding: 0.1, duration: 200, minZoom: 0.3, maxZoom: 1.2 });
      }, 100);
    };

    const flowContainer = document.querySelector('.flow-container');
    if (flowContainer) {
      resizeObserver = new ResizeObserver(() => {
        scheduleFitView();
      });
      resizeObserver.observe(flowContainer);

      mutationObserver = new MutationObserver(() => {
        scheduleFitView();
      });
      mutationObserver.observe(flowContainer, {
        childList: true,
        subtree: true,
      });
    }

    window.addEventListener('resize', scheduleFitView);
    scheduleFitView();

    return () => {
      clearTimeout(resizeTimeout);
      resizeObserver?.disconnect();
      mutationObserver?.disconnect();
      window.removeEventListener('resize', scheduleFitView);
    };
  });
</script>
