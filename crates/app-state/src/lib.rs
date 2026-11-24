use api_client::{ApiError, PageClient};
use shared_types::{Page, ServiceItem, ServiceTicket, DEFAULT_PAGE_LIMIT};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoadState {
    #[default]
    Idle,
    Loading,
    Loaded,
    Failed,
}

impl LoadState {
    pub fn is_idle(&self) -> bool {
        matches!(self, Self::Idle)
    }
    pub fn is_loading(&self) -> bool {
        matches!(self, Self::Loading)
    }
    pub fn is_loaded(&self) -> bool {
        matches!(self, Self::Loaded)
    }
    pub fn is_failed(&self) -> bool {
        matches!(self, Self::Failed)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListState<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub limit: u32,
    pub offset: u32,
    pub state: LoadState,
    pub warning: Option<String>,
    pub error: Option<ApiError>,
}

impl<T> Default for ListState<T> {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            total: 0,
            limit: DEFAULT_PAGE_LIMIT,
            offset: 0,
            state: LoadState::Idle,
            warning: None,
            error: None,
        }
    }
}

impl<T> ListState<T> {
    pub fn begin(&mut self, limit: u32, offset: u32) {
        self.limit = limit;
        self.offset = offset;
        self.state = LoadState::Loading;
    }

    pub fn apply_page(&mut self, page: Page<T>) {
        self.items = page.items;
        self.total = page.total;
        self.limit = page.limit;
        self.offset = page.offset;
        self.state = LoadState::Loaded;
        self.warning = None;
        self.error = None;
    }

    pub fn fail(&mut self, error: ApiError) {
        self.warning = Some(error.to_string());
        self.error = Some(error);
        self.state = LoadState::Failed;
    }

    pub fn page_number(&self) -> u32 {
        self.offset
            .checked_div(self.limit)
            .map_or(0, |page| page + 1)
    }

    pub fn page_count(&self) -> u32 {
        if self.total == 0 || self.limit == 0 {
            1
        } else {
            ((self.total + u64::from(self.limit) - 1) / u64::from(self.limit)) as u32
        }
    }

    pub fn has_previous(&self) -> bool {
        self.offset > 0
    }

    pub fn has_next(&self) -> bool {
        self.total > 0 && u64::from(self.offset) + u64::from(self.limit) < self.total
    }
}

pub async fn load_services<C: PageClient>(
    client: &C,
    limit: u32,
    offset: u32,
) -> ListState<ServiceItem> {
    let mut state = ListState::default();
    state.begin(limit, offset);
    match client.list_services(limit, offset).await {
        Ok(page) => {
            state.apply_page(page);
            state
        }
        Err(error) => {
            state.fail(error);
            state
        }
    }
}

pub async fn load_tickets<C: PageClient>(
    client: &C,
    limit: u32,
    offset: u32,
) -> ListState<ServiceTicket> {
    let mut state = ListState::default();
    state.begin(limit, offset);
    match client.list_tickets(limit, offset).await {
        Ok(page) => {
            state.apply_page(page);
            state
        }
        Err(error) => {
            state.fail(error);
            state
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pagination_math_is_clamped() {
        let mut state = ListState::<ServiceItem>::default();
        assert_eq!(state.page_number(), 1);
        assert_eq!(state.page_count(), 1);

        state.apply_page(Page {
            items: Vec::new(),
            total: 0,
            limit: 9,
            offset: 0,
        });
        assert_eq!(state.page_count(), 1);

        state.apply_page(Page {
            items: Vec::new(),
            total: 25,
            limit: 9,
            offset: 0,
        });
        assert_eq!(state.page_number(), 1);
        assert_eq!(state.page_count(), 3);
        assert!(state.has_next());
        assert!(!state.has_previous());

        state.apply_page(Page {
            items: Vec::new(),
            total: 25,
            limit: 9,
            offset: 18,
        });
        assert_eq!(state.page_number(), 3);
        assert!(!state.has_next());
        assert!(state.has_previous());
    }

    #[test]
    fn load_state_transitions_are_explicit() {
        let mut state = ListState::<ServiceItem>::default();
        assert!(state.state.is_idle());

        state.begin(9, 0);
        assert!(state.state.is_loading());

        state.apply_page(Page {
            items: Vec::new(),
            total: 0,
            limit: 9,
            offset: 0,
        });
        assert!(state.state.is_loaded());

        state.fail(ApiError::Transport("offline".into()));
        assert!(state.state.is_failed());
        assert_eq!(state.warning.as_deref(), Some("connection failed: offline"));
    }
}
